use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    scores.insert("Alice", 80);

    if let Some(score) = scores.get_mut("Alice") {
        *score += 10;
    }

    println!("scores = {:?}", scores);
}