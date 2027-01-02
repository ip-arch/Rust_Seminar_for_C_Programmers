fn main() {
    let samples = [100u16, 250, 600, 900, 1023];
    let total: u32 = samples
        .iter()
        .copied()
        .filter(|&v| v >= 500)
        .map(|v| u32::from(v) * 2)
        .sum();
    println!("total = {}", total);
    println!("{:?}", samples);
}