use std::io;

fn main() {
    let mut buf = String::new();
    println!("1つ目:");
    let n = io::stdin().read_line(&mut buf).expect("入力エラー");
    println!("2つ目:");
    let m = io::stdin().read_line(&mut buf).expect("入力エラー");
    println!("入力結果: {}: {},{}バイト", buf, n, m);
}