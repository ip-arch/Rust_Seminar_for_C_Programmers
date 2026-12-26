use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    scores.insert("Alice", 90);
    scores.insert("Bob", 75);

    let score1: Option<&i32> = scores.get("Alice");
    let score2: Option<&i32> = scores.get("Charlie");
    println!("{:?}", score1);
    println!("{:?}", score2);
}