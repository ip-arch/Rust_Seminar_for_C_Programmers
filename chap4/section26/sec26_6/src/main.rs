fn main() {
    let mut text = String::from("Hello");

    let r = &mut text;

    r.push_str(" Rust");
    r.push('!');

    println!("text = {}", text);
}