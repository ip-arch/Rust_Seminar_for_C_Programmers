use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    scores.insert("Alice", 90);
    scores.insert("Bob", 75);

    println!("contains Bob: {}", scores.contains_key("Bob"));

    let removed = scores.remove("Bob");

    println!("removed Bob: {:?}", removed);
    println!("contains Bob: {}", scores.contains_key("Bob"));

    println!("scores = {:?}", scores);
}