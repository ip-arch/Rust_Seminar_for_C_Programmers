fn min_max(nums: &[i32]) -> (i32, i32) {
    let mut min_val = nums[0];
    let mut max_val = nums[0];
    for &n in &nums[1..] {
        if n < min_val {
            min_val = n;
        }
        if n > max_val {
            max_val = n;
        }
    }
    (min_val, max_val)
}

fn main() {
    let data = [14, -3, 28, 7, 19];
    let (min_v, max_v) = min_max(&data);
    println!("最小値: {}", min_v);
    println!("最大値: {}", max_v);
}