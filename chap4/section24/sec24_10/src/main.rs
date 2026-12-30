#[derive(Debug, Clone, Copy)]
struct RegisterCfg {
    addr: u8,
    value: u8,
    enabled: bool,
}

fn use_cfg(cfg: RegisterCfg) {
    println!(
        "addr=0x{:02X}, val=0x{:02X}, en={}",
        cfg.addr, cfg.value, cfg.enabled
    );
}

fn main() {
    let cfg = RegisterCfg {
        addr: 0x10,
        value: 0x01,
        enabled: true,
    };

    use_cfg(cfg); // cfg の値がコピーされる
    use_cfg(cfg); // 再び利用できる
}