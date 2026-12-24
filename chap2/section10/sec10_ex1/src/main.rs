use std::io;

fn main() {
    let mut buf = String::new();
    println!("1つ目の単語:");
    io::stdin().read_line(&mut buf).expect("入力エラー");
    let first = buf.trim().to_string();
    println!("2つ目の単語:");
    io::stdin().read_line(&mut buf).expect("入力エラー");
    let second = buf.trim().to_string();
    println!("first = [{}], second = [{}]", first, second);
}