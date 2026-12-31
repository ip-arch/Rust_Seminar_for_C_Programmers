fn display<'a>(s: &'a str) {
    println!("{}", s);
}

fn main() {
    let message = String::from("Hello");

    display(&message);
    display("Rust");
}