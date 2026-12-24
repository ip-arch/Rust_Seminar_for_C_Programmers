fn print_text(s: &str) {
    println!("{}", s);
}

fn main() {
    let title = String::from("Rust");

    print_text(&title);

    println!("still usable: {}", title);
}