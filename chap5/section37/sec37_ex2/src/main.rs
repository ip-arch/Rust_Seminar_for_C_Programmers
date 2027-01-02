fn main() {
    let mut adc = [100u16, 200, 300];
    for v in adc.iter_mut() {
        *v += 10;
    }
    println!("{:?}", adc);
}