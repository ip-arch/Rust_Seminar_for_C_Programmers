use std::collections::HashMap;

fn main() {
    let mut prices = HashMap::new();

    prices.insert("apple", 100);
    prices.insert("orange", 150);

    let apple_price = prices.get("apple");

    // 価格取得

    let Some(price_ref) = apple_price else {
        println!("No apple in the prices");
        return;
    };

    // 参照先の値をコピーする。 price_ref の不変借用終了

    let old_price = *price_ref;

    // appleの価格を20円値上げする

    prices.insert("apple", old_price + 20);

    // 値上げ前後の価格を表示

    let new_price = prices["apple"];
    println!("apple = {} -> {}", old_price, new_price);
    println!("prices = {:?}", prices);
}