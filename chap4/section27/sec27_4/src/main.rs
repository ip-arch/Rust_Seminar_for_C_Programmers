fn main() {
    let mut s = String::from("hi");

    let r1 = &s;
    println!("{}", r1);

    let r2 = &mut s;
    r2.push_str("!");

    println!("{}", s);
}