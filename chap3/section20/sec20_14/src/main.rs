fn main() {
    // 空のベクタを作る
    let v1 = vec!["Alice".to_string(), "Becky".to_string()];
    println!("v1 = {:?}", v1);
    // v1[0]を取得
    let first = &v1[0];
    println!("first = {:?}", first);
}