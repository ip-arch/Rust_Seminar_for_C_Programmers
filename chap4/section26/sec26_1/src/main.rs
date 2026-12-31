fn append_suffix(mut s: String) -> String {
    s.push_str("_OK");
    s
}

fn main() {
    let message = String::from("UART");
    let message = append_suffix(message);

    println!("message = {}", message);
}