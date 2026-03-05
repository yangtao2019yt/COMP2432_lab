use libc::{c_char, c_int, c_void};
use std::ffi::CString;
use std::io::Error;

#[link(name = "c")]
unsafe extern "C" {
    pub fn open(path: *const c_char, flags: c_int) -> c_int;
    pub fn close(fd: c_int) -> c_int;
    pub fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    pub fn write(fd: c_int, buf: *const c_void, count: usize) -> isize;
}

// Lab-material style wrapper: convert -1/errno into Result
pub fn read_file(fd: i32, buffer: &mut [u8]) -> Result<isize, Error> {
    unsafe {
        let result = read(fd, buffer.as_mut_ptr() as *mut c_void, buffer.len());
        if result < 0 {
            Err(Error::last_os_error())
        } else {
            Ok(result)
        }
    }
}

fn main() {
    let mut buffer = [0u8; 100];

    // Use O_WRONLY to force read() to fail (typically EBADF)
    let flags = libc::O_WRONLY;
    // let flags = libc::O_RDONLY;
    let path = CString::new("/home/23039264r/lab5/FFI_demo/Cargo.toml").unwrap();

    println!("[Demo 1] Raw read() return value");
    let fd = unsafe { open(path.as_ptr(), flags) };
    let raw = unsafe { read(fd, buffer.as_mut_ptr() as *mut c_void, buffer.len()) };
    println!("raw read() returned: {}", raw);
    let _ = unsafe { close(fd) };
    println!();

    println!("[Demo 2] Wrapper read_file() -> Result");
    let fd = unsafe { open(path.as_ptr(), flags) };
    let wrapped = read_file(fd as i32, &mut buffer);
    println!("read_file() returned: {:?}", wrapped);
    let _ = unsafe { close(fd) };
}
