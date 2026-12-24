// Rust：let だけでは書き換え不可
fn main() {
    let x = 10;
    // x = 20; // コンパイルエラー！（cannot assign twice to immutable variable `x`）
    let mut y = 10;
    println!("変更前: y = {}", y);
    y = 20; // mut が付いているので OK
    println!("変更後: y = {}", y);
}
