// mod nls -l /tmp/lab6_pipels -l /tmp/lab6_pipels -l /tmp/lab6_pipels -l /tmp/lab6_pipeamed_pipe;
mod named_pipe;
use named_pipe::NamedPipe;

fn main() {
    println!("Chapter 4: Named Pipe (FIFO)");
    let fifo_path = "/tmp/lab6_pipe";

    let np = match NamedPipe::create(fifo_path) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("create fifo failed: {}", e);
            eprintln!("if fifo already exists, run: rm -f /tmp/lab6_pipe");
            return;
        }
    };

    let (mut reader, mut writer) = match np.split_pipe() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("split failed: {}", e);
            return;
        }
    };

    unsafe {
        let pid = libc::fork();
        if pid == 0 {
            std::mem::forget(reader);
            if let Err(e) = writer.write(b"Hello from child!\n") {
                eprintln!("child write failed: {}", e);
                libc::_exit(1);
            }
            println!("[Child] message written.");
            libc::_exit(0);
        } else if pid > 0 {
            drop(writer);
            let mut buf = [0_u8; 128];
            let n = reader.read(&mut buf).unwrap();
            println!("[Parent] message received: {}", String::from_utf8_lossy(&buf[..n]));
            libc::waitpid(pid, std::ptr::null_mut(), 0);
        } else {
            eprintln!("fork failed");
        }
    }

    println!("Now check FIFO path: ls -l /tmp/lab6_pipe");
}
