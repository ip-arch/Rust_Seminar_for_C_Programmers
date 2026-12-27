fn average(values: &[u32]) -> Option<f64> {
    if values.is_empty() { return None; }
    let sum: u32 = values.iter().sum();
    Some(sum as f64 / values.len() as f64)
}

fn add_bonus(scores: &mut Vec<u32>, bonus: u32) {
    for s in scores.iter_mut() {
        *s += bonus;
    }
    scores.push(60);   // 追試者の点を追加する、など
}

fn main() {
    let mut scores = vec![60, 70, 80];

    add_bonus(&mut scores, 5);

    println!("更新後: {:?}", scores);
    println!("平均: {:?}", average(&scores));
}