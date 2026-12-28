use std::collections::HashMap;

fn main() {
    let mut scores: HashMap<&str,u32> = HashMap::new();

    scores.insert("Alice", 60);
    scores.insert("Bob", 70);
    scores.insert("Carol", 80);

    for score in scores.values_mut() {
        *score += 5;
    }

    println!("更新後: {:?}", scores);
}