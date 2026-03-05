// src/section4_safe_pipe.rs
use libc::{c_void, close, pipe, read, write};
use std::{cell::Cell, io, marker::PhantomData};

pub struct Pipe {
    read_end: i32,
    write_end: i32,
    _marker: PhantomData<Cell<*const ()>>, // !Send + !Sync (as in notes)
}

impl Pipe {
    pub fn new() -> io::Result<Self> {
        let mut fds = [0i32; 2];
        let rc = unsafe { pipe(fds.as_mut_ptr()) };
        if rc < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            read_end: fds[0],
            write_end: fds[1],
            _marker: PhantomData,
        })
    }

    pub fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
        let n = unsafe { read(self.read_end, buf.as_mut_ptr() as *mut c_void, buf.len()) };
        if n < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(n as usize)
        }
    }

    pub fn write(&self, data: &[u8]) -> io::Result<usize> {
        let n = unsafe { write(self.write_end, data.as_ptr() as *const c_void, data.len()) };
        if n < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(n as usize)
        }
    }

    fn close(&self) -> io::Result<()> {
        let r1 = unsafe { close(self.read_end) };
        let r2 = unsafe { close(self.write_end) };

        if r1 < 0 || r2 < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        println!("dropping now!");
        let _ = self.close(); // Drop can't return Result
    }
}

fn safe_pipe() -> io::Result<()> {
    let pipe = Pipe::new()?;
    panic!("boom"); // 观察仍会打印 [drop] ...
    
    pipe.write(b"Hello, safe pipe!")?;

    let mut buf = [0u8; 100];
    let n = pipe.read(&mut buf)?;

    println!("{}", std::str::from_utf8(&buf[..n]).unwrap());
    Ok(()) // Drop closes both FDs here
}

fn main() -> io::Result<()> {
    safe_pipe()
}
