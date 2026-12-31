fn make_frame() -> Vec<u8> {
    let frame = vec![0xAA, 0x55, 0x01];
    frame
}

fn main() {
    let frame = make_frame();

    println!("{:02X?}", frame);
}