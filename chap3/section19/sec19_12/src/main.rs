fn main() {
    let value: Result<i32, &str> = Ok(10);

    let result = value + 5; // コンパイルエラー
    println!("{}", result);
}