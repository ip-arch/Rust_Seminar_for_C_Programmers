fn first_token(line: &str) -> &str {
    match line.find(',') {
        Some(pos) => &line[..pos],
        None => line,
    }
}

fn main() {
    let owned = String::from("GPIO,13,OUTPUT");
    let literal = "UART,115200";

    println!("owned   -> {}", first_token(&owned));
    println!("literal -> {}", first_token(literal));
}