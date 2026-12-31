fn main() {
    let mut s = String::from("abc");

    let r = &s;

    s.push_str("def");

    println!("{}", r);
}