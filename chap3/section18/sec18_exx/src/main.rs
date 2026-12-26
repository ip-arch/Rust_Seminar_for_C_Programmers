struct Item {
    name: String,
    price: u32,
    discount: Option<u32>,
}

fn main() {
    let item_a = Item {
        name: String::from("商品A"),
        price: 3000,
        discount: Some(10),
    };

    let item_b = Item {
        name: String::from("商品B"),
        price: 2000,
        discount: None,
    };

    for item in [&item_a, &item_b] {
        let price = item
            .discount
            .map(|r| item.price * (100 - r) / 100)
            .unwrap_or(item.price);

        println!("{}：{}円", item.name, price);
    }
}