use std::io;

fn read_line_trimmed(prompt: &str) -> String {
    println!("{}", prompt);
    let mut buf = String::new();
    io::stdin()
        .read_line(&mut buf)
        .expect("標準入力の読み込みに失敗しました");
    buf.trim().to_string()
}

fn main() {
    let name = read_line_trimmed("商品名を入力してください:");
    let price_str = read_line_trimmed("単価（円）を入力してください:");
    let price: i32 = price_str.parse().expect("単価は整数で入力してください");
    let qty_str = read_line_trimmed("個数を入力してください:");
    let qty: i32 = qty_str.parse().expect("個数は整数で入力してください");
    let total = price * qty;
    println!("{}: {}円", name, total);
}