struct Item {
    name: String,
    price: u32,
    stock: u32,
}

impl Item {
    fn sell(&mut self, qty: u32) {
        self.stock -= qty;
    }
}

fn main() {
    let mut item = Item {
        name: String::from("Rust入門"),
        price: 3000,
        stock: 10,
    };

    println!(
        "{}: {}円（在庫{}個）",
        item.name, item.price, item.stock
    );

    item.sell(3);

    println!("販売後の在庫: {}個", item.stock);
}