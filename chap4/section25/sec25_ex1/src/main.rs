fn char_count(s: &String) -> usize {
    s.chars().count()
}

fn main() {
    let text = String::from("Rust入門");

    let n = char_count(&text);

    println!("{}: {}文字", text, n);
}