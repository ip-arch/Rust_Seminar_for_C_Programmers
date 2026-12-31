fn check_header(frame: &[u8]) -> bool {
    frame.len() >= 2
        && frame[0] == 0xAA
        && frame[1] == 0x55
}

fn payload(frame: &[u8]) -> Option<&[u8]> {
    if check_header(frame) { Some(&frame[2..]) } else { None }
}

fn main() {
    let rx_buffer: [u8; 8] = [0xAA, 0x55, 0x10, 0x20, 0x11, 0x22, 0x33, 0x44];
    let packet = payload(&rx_buffer);
    println!("packet = {:?}", packet);
}