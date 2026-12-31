fn main() {
    let mut s = String::from("hello world");

    let word = &s[..5];

    // s.clear(); // コンパイルエラー

    println!("word = {}", word);

    s.clear();

    println!("len after clear = {}", s.len());
}