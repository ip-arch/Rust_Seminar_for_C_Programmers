fn calculate(x: i32) -> i32 {
    let y = 10;
    x + y
}

fn main() {
    let result = calculate(20);
    println!("result = {}", result);
    // println!("x = {}", x);  // コンパイルエラー
    // println!("y = {}", y);  // コンパイルエラー
}