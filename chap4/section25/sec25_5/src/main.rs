fn main() {
    let mut s = String::from("Rust");

    let r1 = &s;
    let r2 = r1;

    println!("r1 = {}", r1);
    println!("r2 = {}", r2);
    println!("s = {}", s);
}