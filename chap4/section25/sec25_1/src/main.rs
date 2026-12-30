fn print_message(msg: String) {
    println!("{}", msg);
}

fn main() {
    let message = String::from("UART_READY");

    print_message(message);

    println!("{}", message); // コンパイルエラー
}