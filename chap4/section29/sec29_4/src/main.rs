fn make_message() -> String {
    let s = String::from("hello");
    s
}

fn main() {
    let message = make_message();

    println!("{}", message);
}