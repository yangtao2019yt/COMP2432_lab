use libc::{c_int, c_void, close, fork, pipe, read, waitpid, write, _exit};

fn try_pipe() {
    let mut fds: [c_int; 2] = [0; 2];

    unsafe {
        pipe(fds.as_mut_ptr());

        let _ = write(fds[1], b"Hello".as_ptr() as *const c_void, 5);

        let mut buf = [0u8; 100];
        let n = read(fds[0], buf.as_mut_ptr() as *mut c_void, buf.len());

        println!("{}", std::str::from_utf8(&buf[..n as usize]).unwrap());

        close(fds[0]);
        close(fds[1]);
    }
}

fn fork_pipe() {
    let mut fds: [c_int; 2] = [0; 2];
    unsafe { pipe(fds.as_mut_ptr()) };

    let (read_fd, write_fd) = (fds[0], fds[1]);
    let mut buf = [0u8; 100];

    let pid = unsafe { fork() };

    if pid == 0 {
        // Child: writer
        unsafe {
            close(read_fd);
            let message = "Hello! Now we use fork()";
            let _ = write(write_fd, message.as_ptr() as *const c_void, message.len());
            close(write_fd);

            // after fork: exit child immediately
            _exit(0);
        }
    } else {
        // Parent: reader (also handles "pid < 0" as "shouldn't happen")
        unsafe {
            close(write_fd);

            let n = read(read_fd, buf.as_mut_ptr() as *mut c_void, buf.len());
            println!("{} (printed by the parent)", std::str::from_utf8(&buf[..n as usize]).unwrap());

            close(read_fd);

            let mut status: c_int = 0;
            let _ = waitpid(pid, &mut status as *mut c_int, 0);
        }
    }
}

fn main() {
    println!("3.1 Single-process (try_pipe)");
    try_pipe();

    println!("3.2 Pipe Across Processes (fork_pipe)");
    fork_pipe();
}
