use std::sync::{Arc, RwLock};
use std::thread;
use std::time::Duration;

fn main() {
    println!("Chapter 3: Arc<RwLock<T>> does NOT share across processes");
    let a = Arc::new(RwLock::new(0_i32));
    let b = Arc::clone(&a);

    unsafe {
        let pid = libc::fork();
        if pid == 0 {
            for _ in 0..1000 {
                {
                    let mut num = a.write().unwrap();
                    *num += 1;
                    println!("[Child] I am incrementing, current value: {}", *num);
                }
                thread::sleep(Duration::from_millis(1));
            }
        } else if pid > 0 {
            for _ in 0..100 {
                {
                    let num = b.read().unwrap();
                    println!("[Parent] I read: {}", *num);
                }
                thread::sleep(Duration::from_millis(10));
            }
            libc::waitpid(pid, std::ptr::null_mut(), 0);
        } else {
            eprintln!("fork failed");
        }
    }
}
