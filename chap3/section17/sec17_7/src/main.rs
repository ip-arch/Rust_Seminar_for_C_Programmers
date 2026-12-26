#[derive(Debug)]
enum StockStatus {
    InStock,
    SoldOut,
}

fn main() {
    let status = StockStatus::InStock;
    println!("{:?}", status);
}