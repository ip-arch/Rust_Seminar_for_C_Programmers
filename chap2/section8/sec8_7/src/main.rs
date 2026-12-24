fn main() {
    let mut port: u8 = 0;

    // bit 0 をセット
    port |= 1 << 0;

    // bit 2 をセット
    port |= 1 << 2;

    println!("{:08b}", port);

    // bit 0 をクリア
    port &= !(1 << 0);

    println!("{:08b}", port);
}