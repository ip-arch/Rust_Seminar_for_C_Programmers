fn main() {
    let data = [10, 20, 30, 40];

    let part = &data[1..5]; // 範囲外アクセス
    println!("{:?}", part);
}