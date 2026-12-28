use std::collections::HashMap;

fn main() {
    let name = String::from("Alice");

    let mut scores = HashMap::new();
    scores.insert(name, 90);

    println!("{}", name);
}