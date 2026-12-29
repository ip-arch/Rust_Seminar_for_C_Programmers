fn main() {
    let data = (
        String::from("UART"),
        115200,
    );

    let name = data.0; // 0番目の要素をムーブ

    println!("name = {}", name);

    // 1番目の要素は u32 なので利用できる
    println!("baud rate = {}", data.1);

    // タプル全体は部分ムーブ済みなので利用できない
    // println!("{:?}", data); // コンパイルエラー
}