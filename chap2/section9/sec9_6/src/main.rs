fn main() {
    let s = String::from("Rust🦀");
    println!("バイト数: {}", s.len());
    println!("文字数  : {}", s.chars().count());
    for (i, c) in s.chars().enumerate() {
        println!("{}番目: {}", i, c);
    }
}