use std::io;

fn main() {
    let scores = [65, 82, 90, 58, 75];
    let mut line = String::new();
    println!("インデックス?:");
    io::stdin().read_line(&mut line).expect("読み込みエラー");
    let i: usize = line.trim().parse().expect("数値を入力してください");
    println!("{}", scores[i]);
}