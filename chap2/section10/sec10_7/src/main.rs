fn main() {
    let s = "abc";
    let result = s.parse::<i32>();
    match result {
        Ok(num) => println!("入力値: {}", num),
        Err(_) => println!("整数を入力してください"),
    }
}