fn get_message() -> &'static str {
    "hello"
}

fn main() {
    let message = get_message();

    println!("{}", message);
}