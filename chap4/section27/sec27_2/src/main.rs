fn main() {
    let mut buf = String::from("init");

    let r1 = &mut buf;
    r1.push_str("A");

    let r2 = &mut buf;
    r2.push_str("B");

    println!("{}", buf);
}