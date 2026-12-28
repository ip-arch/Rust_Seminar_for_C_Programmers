use std::collections::HashMap;

fn main() {
    let mut scores: HashMap<&str, i32> = HashMap::new();

    scores.insert("Alice", 90);
    scores.insert("Bob", 75);
    scores.insert("Carol", 88);

    println!("{:?}", scores);
    println!("len = {}", scores.len());
    println!("is_empty = {}", scores.is_empty());
    println!("Bob's score = {:?}", scores.get("Bob"));
}