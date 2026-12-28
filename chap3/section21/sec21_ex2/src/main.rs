use std::collections::HashMap;

fn main() {
    let tokens = ["led", "uart", "led", "gpio", "uart", "led"];

    let mut counts = HashMap::new();

    for t in tokens {
        let c = counts.entry(t).or_insert(0);
        *c += 1;
    }
    for (word, count) in &counts {
        println!("{}: {}回", word, count);
    }
}