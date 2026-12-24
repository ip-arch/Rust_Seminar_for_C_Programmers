fn main() {
    let input = "42";
    let result: Result<i32, _> = input.parse();
    match result {
        Ok(number) => {
            println!("入力された数値: {}", number);
            if number >= 0 {
                println!("正の数または0です");
            } else {
                println!("負の数です");
            }
        }
        Err(_) => {
            println!("数値に変換できません");
        }
    }
}