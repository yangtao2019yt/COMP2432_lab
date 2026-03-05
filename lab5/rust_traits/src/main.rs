use libc::{c_void, close, fork, read, waitpid, write, _exit};
use std::{
    cell::Cell,
    io::{self, Write},
    marker::PhantomData,
};
mod safe_wrapper;
use safe_wrapper::Pipe;

// 5.2
pub struct PipeReadHalf {
    fd: i32,
    _marker: PhantomData<Cell<*const ()>>, // keep same !Send + !Sync idea
}

impl PipeReadHalf {
    fn new(fd: i32) -> Self {
        Self { fd, _marker: PhantomData }
    }

    // only implement read(), doesn't have write()
    pub fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = unsafe { read(self.fd, buf.as_mut_ptr() as *mut c_void, buf.len()) };
        if n < 0 { Err(io::Error::last_os_error()) } else { Ok(n as usize) }
    }
    
    fn close(&mut self) -> io::Result<()> {
        let rc = unsafe { close(self.fd) };
        if rc < 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
    }
}

impl Drop for PipeReadHalf {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

pub struct PipeWriteHalf {
    fd: i32,
    _marker: PhantomData<Cell<*const ()>>,
}

impl PipeWriteHalf {
    fn new(fd: i32) -> Self {
        Self { fd, _marker: PhantomData }
    }
    
    // only implement write(), doesn't have read()
    pub fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let n = unsafe { write(self.fd, data.as_ptr() as *const c_void, data.len()) };
        if n < 0 { Err(io::Error::last_os_error()) } else { Ok(n as usize) }
    }

    fn close(&mut self) -> io::Result<()> {
        let rc = unsafe { close(self.fd) };
        if rc < 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
    }

}

impl Drop for PipeWriteHalf {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

impl Pipe {
    pub fn split_write_only(self)-> Result<PipeWriteHalf, io::Error> {
        unsafe { close(self.read_end); }
        let half = PipeWriteHalf::new(self.write_end);
        std::mem::forget(self);
        Ok(half)
    }

    pub fn split_read_only(self)-> Result<PipeReadHalf, io::Error> {
        unsafe { close(self.write_end); }
        let half = PipeReadHalf::new(self.read_end);
        std::mem::forget(self);
        Ok(half)
    }
}


// 5.3
impl io::Read for PipeReadHalf {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        // self.read(buf)
        PipeReadHalf::read(self, buf)
    }
}
impl io::Write for PipeWriteHalf {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        // self.write(buf)
        PipeWriteHalf::write(self, buf)
    }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}


fn main() -> io::Result<()> {
    let pipe = Pipe::new()?;

    match unsafe { fork() } {
        0 => {
            // Child: write-only half (can't read at compile time)
            let mut w = pipe.split_write_only()?;
            // w.write(b"Hello from child!")?;
            w.write_all(b"Hello from child!")?;
            unsafe { _exit(0) }
        }
        -1 => return Err(io::Error::last_os_error()),
        pid => {
            // Parent: read-only half (can't write at compile time)
            let mut buf = [0u8; 100];
            let mut r = pipe.split_read_only()?;
            // r.write(b"...trying to write something using read-half");
            let mut out = io::stdout().lock();
            let n = io::copy(&mut r, &mut out)?;
            // let n = r.read(&mut buf)?;
            // println!("{}", std::str::from_utf8(&buf[..n]).unwrap());
            let mut status: i32 = 0;
            unsafe { waitpid(pid, &mut status as *mut i32, 0) };
        }
    }
    Ok(())
}
