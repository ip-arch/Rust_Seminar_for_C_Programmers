fn main() {
    let s1 = String::from("Hello, ");
    let s2 = String::from("Rust!");
    let s3 = s1 + &s2;
    println!("s3 = {}", s3);
    println!("s2 = {}", s2);
    // println!("s1 = {}", s1); // コンパイルエラー
}