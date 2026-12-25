enum ItemStatus {
    Available,
    SoldOut,
    Ordering,
}

struct Item {
    name: String,
    stock: u32,
    status: ItemStatus,
}

fn main() {
    let item = Item {
        name: String::from("Rust入門"),
        stock: 0,
        status: ItemStatus::Ordering,
    };

    match item.status {
        ItemStatus::Available => println!("在庫あり"),
        ItemStatus::SoldOut => println!("売り切れ"),
        ItemStatus::Ordering => println!("取り寄せ中"),
    }
}