mod protocol {
    pub fn frame() -> [u8; 3] {
        let header = frame_header();
        let crc = internal_crc(&header);
        [header[0], header[1], crc]
    }

    fn frame_header() -> [u8; 2] {
        [0xAA, 0x55]
    }

    fn internal_crc(_data: &[u8]) -> u8 {
        0
    }
}

fn main() {
    let frm = protocol::frame();
    println!("frame = {:02X?}", frm);
}