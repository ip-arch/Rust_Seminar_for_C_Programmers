use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    scores.insert("Alice", 90);
    scores.insert("Bob", 75);
    scores.insert("Carol", 88);

    for name in ["Bob", "Dave"] {
        match scores.get(name) {
            Some(s) => println!("{}: {}点", name, s),
            None => println!("{}: データなし", name),
        }
    }
}