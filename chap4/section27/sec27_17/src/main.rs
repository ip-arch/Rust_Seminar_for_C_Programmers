fn main() {
    let mut s = String::from("Rust");

    let r = &s;

    let r2 = &mut s;  // E0502

    println!("{}", r);
    println!("{}", r2);
}