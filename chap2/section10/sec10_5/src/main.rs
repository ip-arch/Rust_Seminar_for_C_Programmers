use std::io;

fn main() {
    let mut line = String::new();
    println!("整数を入力してください:");
    io::stdin()
        .read_line(&mut line)
        .expect("読み込みエラー");
    let num: i32 = line
        .trim()
        .parse()
        .expect("整数として解釈できませんでした");
    println!("2倍すると: {}", num * 2);
}