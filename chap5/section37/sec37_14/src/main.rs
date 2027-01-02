fn main() {
    let samples = [10, 20, 30];
    let mut calls = 0;
    let doubled: Vec<i32> = samples.iter().map(|&x| {
        calls += 1;
        x * 2
    }).collect();
    println!("doubled = {:?}", doubled);
    println!("calls = {}", calls);
}