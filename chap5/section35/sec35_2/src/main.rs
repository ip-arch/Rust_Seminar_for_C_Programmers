use std::rc::Rc;

#[derive(Debug)]
struct BusConfig {
    baud: u32,
}

fn main() {
    let cfg = Rc::new(BusConfig { baud: 115200 });

    println!("initial = {}", Rc::strong_count(&cfg));

    let mut cfg_uart = Rc::clone(&cfg);
    let cfg_log = Rc::clone(&cfg);

    println!("after clone = {}", Rc::strong_count(&cfg));

    println!(
        "uart={}, log={}",
        cfg_uart.baud, cfg_log.baud
    );

    drop(cfg_log);

    println!("after drop = {}", Rc::strong_count(&cfg));

    drop(cfg_uart);

    println!("final = {}", Rc::strong_count(&cfg));
}