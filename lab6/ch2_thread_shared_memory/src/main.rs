use std::sync::{Arc, RwLock};
use std::thread;
use std::time::Duration;

fn main() {
    println!("Chapter 2: Arc<RwLock<T>> shared in threads");
    let a = Arc::new(RwLock::new(0_i32));
    let b = Arc::clone(&a);

    let t1 = thread::spawn(move || {
        for _ in 0..1000 {
            {
                let mut num = a.write().unwrap();
                *num += 1;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });

    let t2 = thread::spawn(move || {
        for _ in 0..100 {
            {
                let num = b.read().unwrap();
                println!("[Thread 2] Reader sees: {}", *num);
            }
            thread::sleep(Duration::from_millis(10));
        }
    });

    t1.join().unwrap();
    t2.join().unwrap();
}
