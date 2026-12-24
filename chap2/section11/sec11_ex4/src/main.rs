fn main() {
    let connected = true;
    let message = match connected {
        true => "接続中",
        false => "切断中",
    };
    println!("{}", message);
}