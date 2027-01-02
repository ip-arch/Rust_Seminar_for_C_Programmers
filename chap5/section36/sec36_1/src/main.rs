fn main() {
    let scale = 2u16;
    let to_mv = |adc: u16| -> u16 { adc * scale };

    let mv = to_mv(512);
    println!("mv = {}", mv);
}