fn main() {
    let frame: [u8; 6] = [0xAA, 0x55, 0x02, 0x10, 0x20, 0xFF];

    let header = &frame[0..2];
    let payload = &frame[2..4];
    let tail = &frame[4..];
    let all = &frame[..];
    let first_three = &frame[..=2];

    println!("header       = {:02X?}", header);
    println!("payload      = {:02X?}", payload);
    println!("tail         = {:02X?}", tail);
    println!("all          = {:02X?}", all);
    println!("first_three  = {:02X?}", first_three);
}