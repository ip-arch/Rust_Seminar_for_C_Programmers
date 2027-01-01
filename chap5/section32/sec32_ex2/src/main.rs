use sec32_ex2_lib::clamp_u16;

fn main() {
    let adc = 1200;
    let value = clamp_u16(adc, 0, 1023);

    println!("adc = {}", value);
}