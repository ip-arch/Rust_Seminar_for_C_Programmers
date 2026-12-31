struct Device {
    rx_count: u32,
    tx_count: u32,
}

fn main() {
    let mut dev = Device {
        rx_count: 100,
        tx_count: 200,
    };

    // ここに処理を追加

    println!("RX = {}", dev.rx_count);
    println!("TX = {}", dev.tx_count);
}