#[derive(Debug)]
enum StockStatus {
    InStock,
    SoldOut,
    Backorder,
}

fn main() {
    let status = StockStatus::InStock;
    println!("{:?}", status);
}