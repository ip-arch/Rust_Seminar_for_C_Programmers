use sec32_5::protocol::checksum;

fn main() {
    let frame = [0xAA, 0x55, 0x01, 0x02];

    println!("checksum = 0x{:02X}", checksum(&frame));
}