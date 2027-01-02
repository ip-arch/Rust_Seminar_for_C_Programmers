fn count_if<F>(items: &[i32], pred: F) -> usize
where
    F: Fn(&i32) -> bool,
{
    let mut count = 0;

    for item in items {
        if pred(item) {
            count += 1;
        }
    }

    count
}

fn main() {
    let threshold = 500;
    let samples = [120, 640, 800, 300, 1023];

    let over = count_if(&samples, |value| *value >= threshold);
    println!("over = {}", over);
}