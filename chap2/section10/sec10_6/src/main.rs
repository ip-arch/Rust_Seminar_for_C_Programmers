use std::io;

fn main() {
    let mut input = String::new();
    println!("整数を入力してください:");
    io::stdin()
        .read_line(&mut input)
        .expect("読み込みエラー");
    let input = input.trim();
    let input: i32 = input.parse().expect("整数に変換できません");
    println!("2倍すると: {}", input * 2);
}
