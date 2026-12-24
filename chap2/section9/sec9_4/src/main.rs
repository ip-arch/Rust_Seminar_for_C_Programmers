fn main() {
    let message = String::from("Hello, Rust!");
    let slice: &str = &message;
    let ref_message = &message;
    let str_message = message.as_str();
    println!("message = {}", message);
    println!("slice   = {}", slice);
    println!("ref_message   = {}", ref_message);
    println!("str_message   = {}", str_message);
}
