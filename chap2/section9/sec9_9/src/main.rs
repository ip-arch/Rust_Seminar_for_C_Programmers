fn main() {
    let message = String::from("Rustあ");
    for (i, c) in message.char_indices() {
        println!("byte index {}: {}", i, c);
    }
}