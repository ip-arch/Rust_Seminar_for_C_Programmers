fn main() {
    let s1 = String::from("hello");
    let mut s2 = s1.clone();

    s2.push_str(" Rust");

    println!("s1 = {}", s1);
    println!("s2 = {}", s2);
}