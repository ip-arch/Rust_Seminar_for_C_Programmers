fn average(nums: &[i32]) -> f64 {
    if nums.is_empty() {
        return 0.0;
    }
    let mut sum = 0;
    for &n in nums {
        sum += n;
    }
    sum as f64 / nums.len() as f64
}

fn main() {
    let scores = [65, 82, 90, 58, 75];
    println!("全体の平均: {:.2}", average(&scores));
    println!("一部の平均: {:.2}", average(&scores[1..4]));
    println!("空のスライス: {:.2}", average(&scores[2..2]));
}