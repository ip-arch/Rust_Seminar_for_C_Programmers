fn main() {
    let x = 10;
    let message = match x {
        10 => "接続中",
        11 => "切断中",
 //       _ => "その他"
    };
    println!("{}", message);
}