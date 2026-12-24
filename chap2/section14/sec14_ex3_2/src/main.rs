fn append_mark(text: &mut String) {
    text.push_str("!");
}

fn main() {
    let mut message = String::from("Hi");
    append_mark(&mut message);
    println!("{}", message);
}