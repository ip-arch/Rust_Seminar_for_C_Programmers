fn main() {
    let data = [100u16, 200, 300, 400];
    let (sum, count) = data.iter().copied()
        .fold((0u32, 0usize), |(sum, count), v| {
            (sum + u32::from(v), count + 1)
        });
    println!("sum = {}, count = {}", sum, count);
}