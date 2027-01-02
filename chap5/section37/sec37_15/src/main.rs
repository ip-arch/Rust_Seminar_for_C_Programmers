fn summarize(samples: &[u16]) -> (Option<u16>, usize) {
    samples.iter().copied().fold((None, 0usize), |(max, count), v| {
        let next_max = Some(match max {
            Some(current) if current > v => current,
            _ => v,
        });
        (next_max, count + 1)
    })
}

fn main() {
    let samples = [120u16, 640, 800, 300];
    let (max, count) = summarize(&samples);
    println!("max = {:?}, count = {}", max, count);
}