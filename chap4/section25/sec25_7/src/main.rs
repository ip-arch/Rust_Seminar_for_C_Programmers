fn print_text(s: &str) {
    println!("{}", s);
}

fn main() {
    let message = String::from("Hello");

    print_text(&message);
    print_text("Rust");
}