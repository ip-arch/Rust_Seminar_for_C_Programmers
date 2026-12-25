use std::io;

fn main() {
    let mut input = String::new();
    println!("数値を入力してください。");
    io::stdin().read_line(&mut input).unwrap();
    let input = input.trim();
    let input: i32 = input.parse().unwrap();
    let input = input * 2;
    println!("2倍した値: {}", input);
}