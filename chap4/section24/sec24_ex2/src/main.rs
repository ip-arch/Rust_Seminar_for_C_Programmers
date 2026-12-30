#[derive(Debug, Clone, Copy)]
struct UartConfig {
    baud: u32,
    parity_even: bool,
}

fn print_cfg(cfg: UartConfig) {
    println!(
        "baud={}, even={}",
        cfg.baud, cfg.parity_even
    );
}

fn main() {
    let cfg = UartConfig {
        baud: 115200,
        parity_even: false,
    };

    print_cfg(cfg);
    print_cfg(cfg);

    println!("元の設定: {:?}", cfg);
}