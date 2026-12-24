fn statistics(scores: &[i32]) -> (i32, i32, f64) {
    if scores.len() == 0 {
        return (0, 0, 0.0);
    }
    let mut max = scores[0];
    let mut min = scores[0];
    let mut total = 0;
    for &score in scores {
        if score > max {
            max = score;
        }
        if score < min {
            min = score;
        }
        total += score;
    }
    let average = total as f64 / scores.len() as f64;
    (max, min, average)
}

fn main() {
    let scores = [85, 72, 93, 68, 90];
    let (max, min, average) = statistics(&scores);
    println!("最高点: {}", max);
    println!("最低点: {}", min);
    println!("平均点: {:.1}", average);
}