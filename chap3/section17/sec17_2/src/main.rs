#[derive(Debug)]
enum StockStatus {
    InStock,
    SoldOut,
    Backorder,
}

fn describe_status(status: &StockStatus) -> &'static str {
    match status {
        StockStatus::InStock => "在庫あり",
        StockStatus::SoldOut => "売り切れ",
        StockStatus::Backorder => "取り寄せ中",
    }
}

fn main() {
    let status = StockStatus::InStock;

    let description = describe_status(&status);

    println!("{:?} -> {}", status, description);
}