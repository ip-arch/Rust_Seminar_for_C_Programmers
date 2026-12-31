struct Device {
    rx_count: u32,
    tx_count: u32,
}

fn main() {
    let mut dev = Device {
        rx_count: 100,
        tx_count: 200,
    };

    // 1. rx_count を不変参照として借用する
    let rx = &dev.rx_count;

    // 2. tx_count を可変参照として借用する
    let tx = &mut dev.tx_count;

    // 3. 参照を使って rx_count の値を表示し、tx_count を10増加させる
    println!("Received: {}", rx);
    *tx += 10;

    // 4. 両方の参照（rx, tx）はここで使い終わり（借用終了）、
    //    構造体のフィールドを直接参照して値を表示できる
    println!("RX = {}", dev.rx_count);
    println!("TX = {}", dev.tx_count);
}