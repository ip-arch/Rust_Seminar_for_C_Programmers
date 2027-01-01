use sec32_ex1::clamp_u16;

fn main() {
    let adc = 1200;
    let value = clamp_u16(adc, 0, 1023);

    println!("value = {}", value);
}