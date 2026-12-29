fn take_ownership(s: String) {
    println!("受け取った文字列: {}", s);
} // ここで s がスコープを抜け、破棄される

fn main() {
    let msg = String::from("UART OK");

    take_ownership(msg); // msg の所有権が関数へ移動

    // println!("{}", msg); // コンパイルエラー
}