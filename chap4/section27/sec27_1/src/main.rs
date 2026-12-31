fn main() {
    let mut buf = String::from("init");

    let r1 = &mut buf;
    let r2 = &mut buf;  // E0499

    r1.push_str("A");
    r2.push_str("B");
}