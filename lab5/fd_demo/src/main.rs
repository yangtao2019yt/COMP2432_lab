// src/section2_pipe.rs
use libc::{close, pipe, read, write};

fn main() {
    // Create pipe: fds[0] = read end, fds[1] = write end
    let mut fds: [i32; 2] = [0; 2];
    unsafe { pipe(fds.as_mut_ptr()) };
    let (read_fd, write_fd) = (fds[0], fds[1]);

    // Write into pipe
    let msg = b"Hello, pipe!";
    unsafe { write(write_fd, msg.as_ptr() as *const _, msg.len()) };

    // Read from pipe
    let mut buf = [0u8; 100];
    let n = unsafe { read(read_fd, buf.as_mut_ptr() as *mut _, buf.len()) };
    println!("{}", std::str::from_utf8(&buf[..n as usize]).unwrap());

    // Both ends must be closed — forgetting causes an FD leak
    unsafe { close(read_fd); close(write_fd); }

}
