use std::collections::HashMap;

fn main() {
    let mut prices = HashMap::new();

    prices.insert("item1", 100);
    prices.insert("item2", 200);

    for key in ["item1", "item3"] {
        if let Some(p) = prices.get_mut(key) {
            *p += 50;
        } else {
            println!("{}: データなし", key);
        }
    }
    println!("{:?}", prices);
}