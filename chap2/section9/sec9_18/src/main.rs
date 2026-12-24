fn print_message(message: &str) {
    println!("{}", message);
}
fn main() {
    let s1 = String::from("Hello, Rust!");
    let s2 = "Hello, C!";
    print_message(&s1);
    print_message(s2);
}