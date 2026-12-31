fn main() {
    let mut s = String::from("hi");

    let r1 = &s;
    let r2 = &mut s;  // E0502

    println!("{}", r1);
    let _ = r2;
}