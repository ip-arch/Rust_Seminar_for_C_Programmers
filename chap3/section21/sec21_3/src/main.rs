use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    scores.insert("Alice", 90);
    scores.insert("Bob", 75);

    match scores.get("Alice") {
        Some(score) => println!("Alice: {}", score),
        None => println!("Alice は未登録"),
    }
    match scores.get("Carol") {
        Some(score) => println!("Carol: {}", score),
        None => println!("Carol は未登録"),
    }
}