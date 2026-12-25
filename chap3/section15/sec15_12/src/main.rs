fn main() {
    let score = 85;
    if score >= 80 {
        let message = "合格です";
        println!("{}", message);
    } else {
        let message = "不合格です";
        println!("{}", message);
    }
    // println!("{}", message);  // コンパイルエラー
}