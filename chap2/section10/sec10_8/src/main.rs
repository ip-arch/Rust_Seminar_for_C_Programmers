use std::io;

fn main() {
    loop {
        let mut input = String::new();
        println!("整数を入力してください:");
        let n = io::stdin()
            .read_line(&mut input)
            .expect("読み込みエラー");
        if n == 0 {
            break; // EOF
        }
        match input.trim().parse::<i32>() {
            Ok(num) => {
                println!("入力値: {}", num);
                break;
            }
            Err(_) => {
                println!("整数ではありません。もう一度入力してください。");
            }
        }
    }
}