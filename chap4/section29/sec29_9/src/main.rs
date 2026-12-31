struct Message {
    text: String,
}

impl Message {
    fn text(&self) -> &str {
        &self.text
    }
}

fn main() {
    let message = Message {
        text: String::from("Hello, Rust!"),
    };

    let text = message.text();

    println!("{}", text);
}