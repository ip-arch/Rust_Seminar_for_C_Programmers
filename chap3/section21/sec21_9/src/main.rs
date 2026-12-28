use std::collections::HashMap;

fn average(scores: &HashMap<&str, i32>) -> Option<f64> {
    if scores.is_empty() {
        return None;
    }

    let sum: i32 = scores.values().sum();
    Some(sum as f64 / scores.len() as f64)
}

fn add_bonus(scores: &mut HashMap<&str, i32>, bonus: i32) {
    for score in scores.values_mut() {
        *score += bonus;
    }
}

fn main() {
    let mut scores = HashMap::new();

    scores.insert("Alice", 60);
    scores.insert("Bob", 70);
    scores.insert("Carol", 80);
    add_bonus(&mut scores, 5);

    println!("更新後: {:?}", scores);
    println!("平均: {:?}", average(&scores));
}