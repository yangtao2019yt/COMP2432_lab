use std::io::Write;

use lab6_cargo_demo::named_pipe::NamedPipe;

fn main() {
    println!("Chapter 4 demo: Named Pipe (FIFO)");

    let fifo_path = "/tmp/lab6_pipe";
    let np = match NamedPipe::create(fifo_path) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("create fifo failed: {}", e);
            eprintln!("if fifo already exists, remove it first: rm -f /tmp/lab6_pipe");
            return;
        }
    };

    let (mut reader, mut writer) = match np.split_pipe() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("split pipe failed: {}", e);
            return;
        }
    };

    unsafe {
        let pid = libc::fork();
        if pid == 0 {
            drop(reader);
            writer.write_all(b"Hello from child!\n").unwrap();
            println!("Child wrote message.");
        } else if pid > 0 {
            drop(writer);
            let mut buf = [0_u8; 128];
            let n = reader.read(&mut buf).unwrap();
            println!("Parent received: {}", String::from_utf8_lossy(&buf[..n]));
            libc::waitpid(pid, std::ptr::null_mut(), 0);
        } else {
            eprintln!("fork failed");
        }
    }

    println!("Now check if fifo is cleaned: ls -l /tmp/lab6_pipe");
}
