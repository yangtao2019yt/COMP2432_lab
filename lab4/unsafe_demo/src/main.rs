pub fn main() {
    println!("\n=== Unsafe Rust Examples ===");
    // basic_unsafe_block();
    // raw_pointers_demo();
    mutating_immutable_data();
}

fn basic_unsafe_block() {
    unsafe {
        println!("Hello from unsafe block!");
    }
}

fn raw_pointers_demo() {
    let string = String::from("This is a normal String");
    let raw_pt: *const String = &string;
    println!("{:?}", raw_pt); // prints address
    // println!("{:?}", *raw_pt); // *you cannot do this without unsafe block
    unsafe {
        println!("{:?}", *raw_pt) // deref requires unsafe
    }
}

fn mutating_immutable_data() {
    let string = String::from("unmutable");
    println!("{:?}", string);
    // string.push_str("unmutable, thus this would be an error..");
    let raw_pt: *const String = &string;
    unsafe {
        let raw_pt2 = raw_pt as *mut String;
        (*raw_pt2).push_str(" mutated!");
        println!("{:?}", *raw_pt2);
    }
}
