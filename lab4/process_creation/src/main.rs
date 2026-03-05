use std::process::Command;

pub fn main() {
    println!("\n=== Process Creation Examples ===");
    example_getpid();
    example_getppid();
    new_process();
}

fn example_getpid() {
    let pid = unsafe { libc::getpid() };
    println!("Current process ID: {}", pid);
}

fn example_getppid() {
    let ppid = unsafe { libc::getppid() };
    println!("Parent process ID: {}", ppid);
}

fn new_process() {
    println!("\n==Information from Subprocess");
    let child = Command::new("ps")
        .spawn()
        .expect("Failed to create new process");
    let output = child.wait_with_output().unwrap();
    println!("exit status: {}", output.status);
}
