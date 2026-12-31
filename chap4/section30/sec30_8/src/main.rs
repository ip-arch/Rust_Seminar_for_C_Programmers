struct View<'a> {
    text: &'a str,
}

fn main() {
    let view;

    {
        let message = String::from("Hello");
        view = View {
            text: &message,
        };
    }

    println!("{}", view.text);
}