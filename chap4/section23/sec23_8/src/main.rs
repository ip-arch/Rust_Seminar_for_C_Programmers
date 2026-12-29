#[derive(Debug)]
struct Packet {
    id: u16,
    payload: String,
}

fn main() {
    let p1 = Packet {
        id: 1,
        payload: String::from("PING"),
    };

    // payload だけをムーブ
    let text = p1.payload;

    println!("text = {}", text);

    // id は Copy 型なので利用できる
    println!("p1.id = {}", p1.id);

    // p1 全体は部分ムーブ済みなので利用できない
    // println!("{:?}", p1); // コンパイルエラー
}