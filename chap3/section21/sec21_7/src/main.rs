use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    scores.insert("Alice", 90);
    scores.insert("Bob", 75);

    for (name, score) in &scores {
        println!("{}: {}点", name, score);
    }

    println!("total entries = {}", scores.len());
}