fn main() {
    let sum: i32 = 245;
    let count: i32 = 3;

    let avg_wrong = (sum / count) as f64;
    let avg_right = sum as f64 / count as f64;

    println!("wrong = {:.2}", avg_wrong);
    println!("right = {:.2}", avg_right);
}