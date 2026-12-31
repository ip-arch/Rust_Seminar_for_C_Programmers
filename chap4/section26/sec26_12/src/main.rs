struct PortState {
    rx_count: u32,
    tx_count: u32,
}

fn record_rx(state: &mut PortState) {
    state.rx_count += 1;
}

fn main() {
    let mut state = PortState {
        rx_count: 0,
        tx_count: 0,
    };

    record_rx(&mut state);

    println!(
        "rx={}, tx={}",
        state.rx_count,
        state.tx_count
    );
}