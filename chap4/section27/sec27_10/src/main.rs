fn main() {
    let mut s = String::from("hello");

    {
        let r = &s;
        println!("{}", r);
    }  // ブロックを抜ける

    s.push_str(" world");

    println!("{}", s);
}