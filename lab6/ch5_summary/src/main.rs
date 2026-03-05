fn main() {
    println!("Chapter 5: Summary");
    println!("---------------------------------------------");
    println!("Signal         : notification only, no payload");
    println!("Anonymous pipe : byte stream, usually parent-child");
    println!("Named pipe     : byte stream via FIFO path");
    println!("Arc<RwLock<T>> : works for threads, not processes");
    println!("Process IPC    : use OS mechanisms (pipe/fifo/shm)");
    println!("---------------------------------------------");
}
