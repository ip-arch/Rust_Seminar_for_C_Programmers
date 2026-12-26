struct Item {
    name: String,
    price: u32,
    discount: Option<u32>,
}

fn print_item_price(item: &Item) {
    let final_price = match item.discount {
        Some(rate) => item.price * (100 - rate) / 100,
        None => item.price,
    };

    match item.discount {
        Some(rate) => println!("{}：{}円（{}%割引適用）", item.name, final_price, rate),
        None => println!("{}：{}円（割引なし）", item.name, final_price),
    }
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

    print_item_price(&item_a);
    print_item_price(&item_b);
}