enum ItemStatus {
    Available,
    SoldOut,
    Ordering,
    BackOrder {days : u32 },
}

struct Item {
    name: String,
    price: u32,
    status: ItemStatus,
}

fn print_item_status(item: &Item) {
    let message = match &item.status {
        ItemStatus::Available =>
            String::from("現在購入できます。"),
        ItemStatus::SoldOut =>
            String::from("申し訳ありません、売り切れです。"),
        ItemStatus::Ordering =>
            String::from("ただいま取り寄せ中です。入荷までお待ちください。"),
        ItemStatus::BackOrder { days } =>
            format!(
                "ただいま取り寄せ中です。入荷まで{}日、お待ちください。",
                days
            ),
    };
    println!("{}（{}円）: {}", item.name, item.price, message);
}

fn main() {
    let item1 = Item {
        name: String::from("メカニカルキーボード"),
        price: 12000,
        status: ItemStatus::Available,
    };
    let item2 = Item {
        name: String::from("ワイヤレスマウス"),
        price: 4500,
        status: ItemStatus::SoldOut,
    };
    let item3 = Item {
        name: String::from("USB-Cハブ"),
        price: 3200,
        status: ItemStatus::Ordering,
    };
        let item4 = Item {
        name: String::from("DDR5-DIMM 32GB"),
        price: 252000,
        status: ItemStatus::BackOrder{days:50},
    };
    print_item_status(&item1);
    print_item_status(&item2);
    print_item_status(&item3);
    print_item_status(&item4);
}