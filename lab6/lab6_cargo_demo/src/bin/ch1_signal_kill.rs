fn example_zombie() {
    unsafe {
        let pid = libc::fork();
        match pid {
            0 => {
                println!(
                    "Child: My PID is {}, parent is {}",
                    libc::getpid(),
                    libc::getppid()
                );
                std::thread::sleep(std::time::Duration::from_secs(35));
                println!("Child: Exiting now.");
            }
            1.. => {
                println!("Parent: My PID is {}, child PID is {}", libc::getpid(), pid);
                std::thread::sleep(std::time::Duration::from_secs(2));
                println!("Parent: Child may be zombie now. Use ps in another terminal.");
                std::thread::sleep(std::time::Duration::from_secs(40));
                println!("Parent: Collecting child with waitpid...");

                let mut status: libc::c_int = 0;
                let wait_result = libc::waitpid(pid, &mut status as *mut libc::c_int, 0);
                if wait_result > 0 {
                    println!(
                        "Parent: Collected child. raw status: {}, wait result: {}",
                        status, wait_result
                    );
                } else {
                    println!("Parent: waitpid failed.");
                }
            }
            _ => {
                eprintln!("fork failed.");
            }
        }
    }
}

fn main() {
    println!("Chapter 1 demo: Signals and kill()");
    println!("Tip: while parent is sleeping, run `kill -9 <child_pid>` in another terminal.");
    example_zombie();
}
