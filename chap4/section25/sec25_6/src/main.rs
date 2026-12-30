fn calc_length(s: &String) -> usize {
    s.len()
}

fn main() {
    let msg = String::from("UART_READY");

    let len = calc_length(&msg);

    println!("{} (len = {})", msg, len);
}