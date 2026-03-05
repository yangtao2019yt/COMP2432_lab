// main.rs 或 src/main.rs

fn main() {
    println!("=== Lab 4 - Fork Examples ===");
    println!("PID: {}", unsafe { libc::getpid() });

    // 取消注释想运行的示例
    //example_fork();
    // example_orphan();
    example_zombie();
}

// 4.1 Basic Fork - 父进程等待子进程
fn example_fork() {
    println!("\n--- 4.1 Basic Fork ---");
    unsafe {
        let pid = libc::fork();
        match pid {
            0 => {
                // 子进程
                println!("Child: My PID is {}", libc::getpid());
                libc::exit(0);
            }
            p if p > 0 => {
                // 父进程
                println!("Parent: Created child {}", p);
                let mut status: libc::c_int = 0;
                libc::waitpid(p, &mut status, 0);
                println!("Parent: Child exited with status: {}", status);
            }
            _ => {
                eprintln!("Fork failed!");
            }
        }
    }
}

// 4.2 Orphan Process - 父进程先退出，子进程被 init 收养
fn example_orphan() {
    println!("\n--- 4.2 Orphan Processes ---");
    unsafe {
        let pid = libc::fork();
        match pid {
            0 => {
                // 子进程
                let orig_ppid = libc::getppid();
                println!(
                    "Child: pid={}, parent={} (before parent exits)", 
                    libc::getpid(), 
                    orig_ppid
                );
                std::thread::sleep(std::time::Duration::from_secs(2));
                let new_ppid = libc::getppid();
                println!(
                    "Child: pid={}, parent={} (adopted by init/reaper, was {})", 
                    libc::getpid(), 
                    new_ppid, 
                    orig_ppid
                );
                libc::_exit(0);
            }
            p if p > 0 => {
                // 父进程立即退出
                println!("Parent: exiting now, child is {}", p);
                libc::_exit(0);
            }
            _ => {
                eprintln!("Fork failed!");
            }
        }
    }
}

// 4.3 Zombie Process - 子进程退出但父进程不回收
fn example_zombie() {
    println!("\n--- 4.3 Zombie Processes ---");
    println!("(Parent will sleep 30s, use `ps aux | grep defunct` to observe zombie)");
    
    unsafe {
        let pid = libc::fork();
        match pid {
            0 => {
                // 子进程立即退出，变成 zombie
                println!("Child: Exiting now.");
                libc::exit(0);
            }
            p if p > 0 => {
                // 父进程睡眠 30 秒，期间不回收子进程
                println!("Parent: Child {} created, sleeping 30s...", p);
                std::thread::sleep(std::time::Duration::from_secs(30));
                
                // 最后回收子进程，清除 zombie
                let mut status: libc::c_int = 0;
                libc::waitpid(p, &mut status, 0);
                println!("Parent: Reaped zombie child.");
            }
            _ => {
                eprintln!("Fork failed!");
            }
        }
    }
}
