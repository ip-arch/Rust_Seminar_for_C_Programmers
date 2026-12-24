fn main() {
    let scores = [65, 82, 90, 58, 75];
    let mut total = 0;
    for score in scores {
        println!("{}", score);
        total += score;
    }
    let average = total as f64 / scores.len() as f64;
    println!("合計: {}", total);
    println!("平均: {:.2}", average);
}