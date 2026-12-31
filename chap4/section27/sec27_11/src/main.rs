fn main() {
    let mut message = String::from("Rust");

    let len = message.len();

    message.push_str(" language");

    println!("length = {}", len);
    println!("message = {}", message);
}