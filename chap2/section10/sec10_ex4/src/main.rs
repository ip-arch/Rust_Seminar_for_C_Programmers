use std::io;

fn read_line_trimmed(prompt: &str) -> String {
    println!("{}", prompt);
    let mut buf = String::new();
    let n = io::stdin()
        .read_line(&mut buf)
        .expect("標準入力の読み込みに失敗しました");
    if n == 0 {
        println!("EOFを検出しました");
        std::process::exit(1); // EOF なのでプログラム終了
    }
    buf.trim().to_string()
}

fn main() {
    let name = read_line_trimmed("商品名を入力してください:");
    let price = loop {
        let price_str = read_line_trimmed("単価（円）を入力してください:");
        match price_str.parse::<i32>() {
            Ok(p) => {
                break p;
            }
            Err(_) => {
                println!("整数ではありません。単価は整数で入力してください。");
            }
        }
    };
    let qty = loop {
        let qty_str = read_line_trimmed("個数を入力してください:");
        match qty_str.parse::<i32>() {
            Ok(q) => {
                break q;
            }
            Err(_) => {
                println!("整数ではありません。個数は整数で入力してください。");
            }
        }
    };
    let total = price * qty;
    println!("{}: {}円", name, total);
}