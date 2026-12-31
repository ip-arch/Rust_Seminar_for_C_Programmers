struct Device {
    rx_count: u32,
    tx_count: u32,
}

fn main() {
    let mut dev = Device {
        rx_count: 10,
        tx_count: 20,
    };

    let rx = &mut dev.rx_count;
    let tx = &mut dev.tx_count;

    *rx += 1;
    *tx += 2;

    println!("RX = {}", rx);
    println!("TX = {}", tx);
}