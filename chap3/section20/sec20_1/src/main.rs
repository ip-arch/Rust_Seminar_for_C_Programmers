fn main() {
    let mut numbers: Vec<i32> = Vec::new();
    numbers.push(10);
    numbers.push(20);
    numbers.push(30);
    println!("{:?}", numbers);
    println!("len = {}", numbers.len());
    println!("is_empty = {}", numbers.is_empty());
}