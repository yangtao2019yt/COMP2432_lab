use std::process::{self, ExitCode};
use std::io::{self, Write};

// 3.4 Exit with Result - 辅助函数
fn exit_with_result() -> Result<(), Box<dyn std::error::Error>> {
    Err("error message".into())
}

fn main() -> ExitCode {
    println!("=== Process Exit Examples ===");
    println!("1. process::exit(3) - Direct exit with code 3");
    println!("2. process::abort() - Abort");
    println!("3. ExitCode::from(0) - Exit with code 0");
    println!("4. ExitCode::SUCCESS - Success");
    println!("5. ExitCode::from(1) - Exit with code 1");
    println!("6. Return Err - Exit with error (code 1)");
    println!("7. panic!() - Panic");
    print!("Select (1-7): ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    match input.trim() {
        // 3.1 Direct Exit with process::exit()
        "1" => {
            println!("This process ends with exit code 3");
            process::exit(3);
        }
        // 3.2 Abort
        "2" => {
            println!("Aborting...");
            process::abort();
        }
        // 3.3 Exit Codes
        "3" => {
            println!("Exit with code 0");
            return ExitCode::from(0);
        }
        "4" => {
            println!("Exit with SUCCESS");
            return ExitCode::SUCCESS;
        }
        "5" => {
            println!("Exit with code 1");
            return ExitCode::from(1);
        }
        // 3.4 Exit with Result
        "6" => {
            println!("This process returns an error");
            match exit_with_result() {
                Ok(_) => return ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("Error: {}", e);
                    return ExitCode::FAILURE;
                }
            }
        }
        // 3.5 Panic
        "7" => {
            println!("This process panics!");
            panic!("This process panics and cleans up before exiting!");
        }
        _ => {
            println!("Invalid option, exiting with code 0");
            return ExitCode::SUCCESS;
        }
    }
}
