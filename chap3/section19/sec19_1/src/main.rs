fn main() {
    let ok_val: Result<i32, &str> = Ok(42);
    let err_val: Result<i32, &str> = Err("数値に変換できません");

    println!("{:?}", ok_val);
    println!("{:?}", err_val);
}