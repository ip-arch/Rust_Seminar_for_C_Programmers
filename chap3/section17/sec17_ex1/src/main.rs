enum StockStatus {
    InStock,
    SoldOut,
    Backorder,
}

struct Item {
    name: String,
    price: u32,
    stock: u32,
    status: StockStatus,
}

impl Item {
    fn sell(&mut self, quantity: u32) {
        if self.stock >= quantity {
            self.stock -= quantity;
            if self.stock == 0 {
                self.status = StockStatus::SoldOut;
            }
        } else {
            println!("在庫が不足しています（現在の在庫: {}個）", self.stock);
        }
    }
    fn status_text(&self) -> &'static str {
        match self.status {
            StockStatus::InStock => "在庫あり",
            StockStatus::SoldOut => "売り切れ",
            StockStatus::Backorder => "取り寄せ中",
        }
    }
}

fn main() {
    let mut item = Item {
        name: String::from("USBケーブル"),
        price: 800,
        stock: 5,
        status: StockStatus::InStock,
    };
    println!("初期状態: {} / 在庫: {}個 ({})", item.name, item.stock, item.status_text());
    item.sell(3);
    println!("3個販売後: {} / 在庫: {}個 ({})", item.name, item.stock, item.status_text());
    item.sell(2);
    println!("2個販売後: {} / 在庫: {}個 ({})", item.name, item.stock, item.status_text());
}