fn main() {
    let samples = [100u16, 250, 600, 900];
    let (total, count) = samples.iter().copied()
        .filter(|&v| v >= 500)
        .fold((0u32, 0usize), |(sum, n), v| {
            (sum + u32::from(v), n + 1)
        });
    println!("total = {}, count = {}", total, count);
}