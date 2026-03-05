use core::fmt;
use std::cell::Cell;
use std::io;
use std::marker::PhantomData;

use libc::{close, mkfifo, pipe, read, write};

#[derive(Debug)]
pub struct Pipe {
    read_end: i32,
    write_end: i32,
    _marker: PhantomData<Cell<*const ()>>,
}

impl Pipe {
    pub fn new() -> io::Result<Self> {
        let mut fds: [i32; 2] = [0; 2];
        unsafe {
            if pipe(fds.as_mut_ptr()) == -1 {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(Pipe {
            read_end: fds[0],
            write_end: fds[1],
            _marker: PhantomData::<Cell<*const ()>>,
        })
    }

    fn close(&self) {
        unsafe {
            close(self.read_end);
            close(self.write_end);
        }
    }

    pub fn split(self) -> (PipeReadHalf, PipeWriteHalf) {
        let read_half = PipeReadHalf::new(self.read_end);
        let write_half = PipeWriteHalf::new(self.write_end);
        std::mem::forget(self);
        (read_half, write_half)
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        self.close();
    }
}

pub struct PipeReadHalf {
    read_end: i32,
    _marker: PhantomData<Cell<*const ()>>,
}

impl PipeReadHalf {
    fn new(read_end: i32) -> Self {
        PipeReadHalf {
            read_end,
            _marker: PhantomData::<Cell<*const ()>>,
        }
    }

    pub fn read(&self, buffer: &mut [u8]) -> io::Result<usize> {
        unsafe {
            let bytes_read = read(self.read_end, buffer.as_mut_ptr() as *mut _, buffer.len());
            if bytes_read == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(bytes_read as usize)
        }
    }

    pub fn bytes_available(&self) -> io::Result<usize> {
        unsafe {
            let mut count: libc::c_int = 0;
            if libc::ioctl(self.read_end, libc::FIONREAD, &mut count) == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(count as usize)
        }
    }

    fn close(&self) -> io::Result<()> {
        unsafe {
            if close(self.read_end) == -1 {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(())
    }
}

impl Drop for PipeReadHalf {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

pub struct PipeWriteHalf {
    write_end: i32,
    _marker: PhantomData<Cell<*const ()>>,
}

impl PipeWriteHalf {
    fn new(write_end: i32) -> Self {
        PipeWriteHalf {
            write_end,
            _marker: PhantomData::<Cell<*const ()>>,
        }
    }

    pub fn write(&self, data: &[u8]) -> io::Result<usize> {
        unsafe {
            let bytes_written = write(self.write_end, data.as_ptr() as *const _, data.len());
            if bytes_written == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(bytes_written as usize)
        }
    }

    fn close(&self) -> io::Result<()> {
        unsafe {
            if close(self.write_end) == -1 {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(())
    }
}

impl Drop for PipeWriteHalf {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

pub struct NamedPipe {
    path: String,
    close_on_drop: bool,
}

impl NamedPipe {
    pub fn load(path: &str) -> io::Result<Self> {
        let c_path = std::ffi::CString::new(path)?;
        unsafe {
            let mut stat_buf: libc::stat = std::mem::zeroed();
            if libc::stat(c_path.as_ptr(), &mut stat_buf) == -1 {
                return Err(io::Error::last_os_error());
            }
            if (stat_buf.st_mode & libc::S_IFMT) != libc::S_IFIFO {
                return Err(io::Error::other("Path is not a named pipe"));
            }
        }
        Ok(NamedPipe {
            path: path.to_string(),
            close_on_drop: false,
        })
    }

    pub fn create(path: &str) -> io::Result<Self> {
        let c_path = std::ffi::CString::new(path)?;
        unsafe {
            if mkfifo(c_path.as_ptr(), 0o644) == -1 {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(NamedPipe {
            path: path.to_string(),
            close_on_drop: true,
        })
    }

    pub fn delete_when_dropped(&mut self) {
        self.close_on_drop = true;
    }

    pub fn split_pipe(&self) -> io::Result<(NamedPipeRead, NamedPipeWrite)> {
        let (pipe1_read, pipe1_write) = Pipe::new()?.split();
        let (pipe2_read, pipe2_write) = Pipe::new()?.split();
        Ok((
            NamedPipeRead::new(self.close_on_drop, pipe1_read, pipe2_write, self.path.clone()),
            NamedPipeWrite::new(self.close_on_drop, pipe2_read, pipe1_write, self.path.clone()),
        ))
    }
}

impl Drop for NamedPipe {
    fn drop(&mut self) {
        std::thread::sleep(std::time::Duration::from_secs(30));
        if self.close_on_drop {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

impl fmt::Debug for NamedPipe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NamedPipe")
            .field("path", &self.path)
            .finish()
    }
}

pub struct NamedPipeRead {
    pipe: Option<PipeReadHalf>,
    file_path: String,
    close_on_drop: bool,
    info_in: PipeReadHalf,
    info_out: PipeWriteHalf,
}

impl NamedPipeRead {
    fn new(
        close_on_drop: bool,
        info_in: PipeReadHalf,
        info_out: PipeWriteHalf,
        file_path: String,
    ) -> Self {
        NamedPipeRead {
            pipe: None,
            file_path,
            close_on_drop,
            info_in,
            info_out,
        }
    }

    fn open_pipe(&mut self) -> io::Result<()> {
        if self.pipe.is_some() {
            return Ok(());
        }
        let c_path = std::ffi::CString::new(self.file_path.clone())?;
        let fd = unsafe { libc::open(c_path.as_ptr(), libc::O_RDONLY) };
        if fd == -1 {
            return Err(io::Error::last_os_error());
        }
        self.pipe = Some(PipeReadHalf::new(fd));
        Ok(())
    }

    pub fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.pipe.is_none() {
            self.open_pipe()?;
        }
        self.pipe.as_ref().expect("opened").read(buffer)
    }

    fn close(&mut self) -> io::Result<()> {
        if self.info_in.bytes_available()? > 0 && self.close_on_drop {
            let mut named = NamedPipe::load(&self.file_path)?;
            named.delete_when_dropped();
            return Ok(());
        }
        self.info_out.write(b"1")?;
        Ok(())
    }
}

impl Drop for NamedPipeRead {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

pub struct NamedPipeWrite {
    pipe: Option<PipeWriteHalf>,
    file_path: String,
    close_on_drop: bool,
    info_in: PipeReadHalf,
    info_out: PipeWriteHalf,
}

impl NamedPipeWrite {
    fn new(
        close_on_drop: bool,
        info_in: PipeReadHalf,
        info_out: PipeWriteHalf,
        file_path: String,
    ) -> Self {
        NamedPipeWrite {
            pipe: None,
            file_path,
            close_on_drop,
            info_in,
            info_out,
        }
    }

    fn open_pipe(&mut self) -> io::Result<()> {
        if self.pipe.is_some() {
            return Ok(());
        }
        let c_path = std::ffi::CString::new(self.file_path.clone())?;
        let fd = unsafe { libc::open(c_path.as_ptr(), libc::O_WRONLY) };
        if fd == -1 {
            return Err(io::Error::last_os_error());
        }
        self.pipe = Some(PipeWriteHalf::new(fd));
        Ok(())
    }

    pub fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if self.pipe.is_none() {
            self.open_pipe()?;
        }
        self.pipe.as_ref().expect("opened").write(data)
    }

    fn close(&mut self) -> io::Result<()> {
        if self.info_in.bytes_available()? > 0 && self.close_on_drop {
            let mut named = NamedPipe::load(&self.file_path)?;
            named.delete_when_dropped();
            return Ok(());
        }
        self.info_out.write(b"1")?;
        Ok(())
    }
}

impl Drop for NamedPipeWrite {
    fn drop(&mut self) {
        let _ = self.close();
    }
}
