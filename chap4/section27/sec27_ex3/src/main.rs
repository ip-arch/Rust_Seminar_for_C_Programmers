use std::collections::HashMap;

fn main() {
    let mut prices = HashMap::new();

    prices.insert("apple", 100);
    prices.insert("orange", 150);

    let apple_price = prices.get("apple");

    // appleの価格を20円値上げする

    println!("apple = {:?}", apple_price);
    println!("prices = {:?}", prices);
}