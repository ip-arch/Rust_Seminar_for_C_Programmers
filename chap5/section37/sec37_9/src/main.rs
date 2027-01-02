fn main() {
    let adc = [100u16, 200, 300];
    let mv: Vec<u32> = adc.iter().map(|&x| u32::from(x) * 2).collect();
    println!("{:?}", mv);
    println!("{:?}", adc);
}