fn main() {
    let s = String::from("Rust");
    let r = &s;

    println!("reference = {}", r);
    println!("original = {}", s);
}