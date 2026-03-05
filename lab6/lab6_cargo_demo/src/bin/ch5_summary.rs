fn main() {
    println!("Chapter 5 summary");
    println!("-----------------------------------------------");
    println!("Signal      : notification only, no payload");
    println!("Anonymous pipe : byte stream, parent-child");
    println!("Named pipe  : byte stream via FIFO path, any processes");
    println!("Arc<RwLock> : shared memory in threads only");
    println!("Process IPC : must use OS IPC (pipe/fifo/shm/mmap)");
    println!("-----------------------------------------------");
}
