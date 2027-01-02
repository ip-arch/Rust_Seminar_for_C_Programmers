fn main() {
    let nums = [1, 2, 3, 4, 5, 6];
    let squared_evens: Vec<i32> = nums.iter().copied()
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .collect();
    println!("{:?}", squared_evens);
}