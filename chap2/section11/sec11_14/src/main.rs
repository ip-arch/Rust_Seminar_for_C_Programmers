fn main() {
    let input = "42";
    let parsed: Result<i32, _> = input.parse();
    let message = match parsed {
        Ok(n) => format!("数値として読み込みました: {}", n),
        Err(_) => String::from("数値への変換に失敗しました"),
    };
    println!("{}", message);
}