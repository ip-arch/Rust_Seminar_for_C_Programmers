fn main() {
    let parsed: Result<i32, _> = "128".parse();

    if let Ok(n) = parsed {
        println!("変換成功: {}", n);
    }

    let invalid: Result<i32, _> = "abc".parse();

    if let Err(e) = invalid {
        println!("変換失敗: {}", e);
    }
}