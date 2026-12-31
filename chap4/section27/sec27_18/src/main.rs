fn main() {
    let mut s = String::from("Rust");

    let r = &s;

    let r2 = &mut s;
    r2.push_str("!");

    println!("{}", r2);
}
