fn divide(a: i32, b: i32) -> Result<i32, &'static str> {
    if b == 0 {
        Err("0で割ることはできません")
    } else {
        Ok(a / b)
    }
}

fn main() {
    divide(10, 0);   // 戻り値を使っていない
}