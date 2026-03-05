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
                std::thread::sleep(std::time::Duration::from_secs(15));
                println!("Child: Exiting now.");
            }
            1.. => {
                println!("Parent: My PID is {}, child PID is {}", libc::getpid(), pid);
                std::thread::sleep(std::time::Duration::from_secs(2));
                println!("Parent: After sleep, I think my child is a zombie now. \
                    Please check with 'ps' command. \
                    I will sleep for a while before collecting my child.");
                std::thread::sleep(std::time::Duration::from_secs(20));
                println!("Parent: Now I will collect my child.");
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
    // println!("Chapter 1: Signals and kill()");
    println!("Tip: run `kill -9 <child_pid>` while parent is sleeping.\n");
    println!("Note: status 0 indicates EXIT_SUCCESS, 1 indicates EXIT_FAILURE \
        ; status 9 indicates libc::SIGKILL (cannot be caught or ignored) and 15 indicates libc::SIGTERM.\n");
    example_zombie();
}
