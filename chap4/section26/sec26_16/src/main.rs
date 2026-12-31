fn main() {
    let mut s = String::from("hi");

    let r1 = &s;
    let r2 = &mut s;

    println!("{}", r1);
    println!("{}", r2);
}