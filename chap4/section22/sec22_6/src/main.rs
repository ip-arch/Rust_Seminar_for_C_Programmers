fn make_greeting() -> String {
    String::from("hello")
}

fn main() {
    let msg = make_greeting();
    println!("{}", msg);
}
