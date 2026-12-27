fn main() {
    let values = vec![10, 20, 30, 40];

    if values.is_empty() {
        println!("データがありません");
        return;
    }

    let mut sum = 0;

    for v in &values {
        sum += *v;
    }

    let avg = sum as f64 / values.len() as f64;

    println!(
        "件数={}, 合計={}, 平均={:.1}",
        values.len(),
        sum,
        avg
    );
}