fn main() {
    let s = String::from("hello");

    let r1 = &s; // sへの不変参照
    let r2 = &s; // もう一つ参照を作成

    println!("r1 = {}", r1);
    println!("r2 = {}", r2);
    println!("s = {}", s);
}