mod unsafe_rust;
mod process_creation;
mod process_exit;
mod fork_examples;

use std::io::{self, Write};

fn main() {
    loop {
        println!("\n=== Lab 4: Unsafe Rust and Process Programming ===");
        println!("1. Unsafe Rust Examples");
        println!("2. Process Creation (ps, getpid, getppid)");
        println!("3. Process Exit Examples");
        println!("4. Fork Examples (basic/orphan/zombie)");
        println!("0. Exit");
        print!("Select an option: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        
        match input.trim() {
            "1" => unsafe_rust::run_examples(),
            "2" => process_creation::run_examples(),
            "3" => process_exit::run_examples(),
            "4" => fork_examples::run_examples(),
            "0" => break,
            _ => println!("Invalid option!"),
        }
    }
}
