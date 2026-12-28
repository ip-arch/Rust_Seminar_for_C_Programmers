use std::collections::HashMap;

fn main() {
    let words = ["ok", "err", "ok", "ok", "warn", "err"];
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for w in words {
        let count = counts.entry(w).or_insert(0);
        *count += 1;
    }

    println!("{:?}", counts);
}