fn main() {
    let mut nums = vec![1, 2, 3];

    let mut additions = Vec::new();

    // 走査と追加対象の収集
    for &n in &nums {
        if n < 3 {
            additions.push(n * 2);
        }
    }

    // 走査が終わってから追加
    nums.extend(additions);

    println!("nums = {:?}", nums);
}