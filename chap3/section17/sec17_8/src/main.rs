#[derive(PartialEq)]
enum StockStatus {
    InStock,
    SoldOut,
    Backorder,
}

fn main() {
    let status = StockStatus::InStock;
    if status == StockStatus::InStock {
        println!("在庫があります");
    }
}