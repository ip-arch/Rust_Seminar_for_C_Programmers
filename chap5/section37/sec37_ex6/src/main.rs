fn summarize(data: &[u16]) -> (Option<u16>, Option<u16>) {
    data.iter().copied().fold((None, None), |(max, min), v| {
        let max = Some(match max {
            Some(m) if m > v => m,
            _ => v,
        });
        let min = Some(match min {
            Some(m) if m < v => m,
            _ => v,
        });

        (max, min)
    })
}

fn main() {
    println!("{:?}", summarize(&[120, 640, 800, 300]));
    println!("{:?}", summarize(&[]));
}