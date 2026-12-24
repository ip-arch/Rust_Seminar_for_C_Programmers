fn main() {
    let message = String::from("Hello, Rust!");
    let slice = &message[0..5];
    println!("{}", slice);
}