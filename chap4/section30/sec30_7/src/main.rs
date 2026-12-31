struct View<'a> {
    text: &'a str,
}

fn main() {
    let message = String::from("Hello, Rust!");

    let view = View {
        text: &message,
    };

    println!("{}", view.text);
}