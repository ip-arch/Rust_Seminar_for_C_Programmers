use std::io;

fn main() {
    let mut input = String::new();

    println!("名前を入力してください:");

    io::stdin()
        .read_line(&mut input)
        .expect("標準入力の読み込みに失敗しました");

    println!("こんにちは、{}さん！", input.trim());
}