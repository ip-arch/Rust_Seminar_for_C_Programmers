fn count_bytes(text: &str) -> usize {
    text.len()
}

fn main() {
    let message = String::from("Hello");
    let len = count_bytes(&message);

    println!("{}: {} bytes", message, len);
}