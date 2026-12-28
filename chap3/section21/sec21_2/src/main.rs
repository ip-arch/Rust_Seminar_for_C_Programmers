use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    let prev1 = scores.insert("Alice", 90);
    let prev2 = scores.insert("Alice", 95);

    println!("prev1 = {:?}", prev1);
    println!("prev2 = {:?}", prev2);
    println!("scores = {:?}", scores);
}