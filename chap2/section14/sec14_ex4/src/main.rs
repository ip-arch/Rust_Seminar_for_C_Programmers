fn sum(numbers: &[i32]) -> i32 {
    let mut total = 0;
    for &n in numbers {
        total += n;
    }
    total
}

fn main() {
    let values = [10, 20, 30, 40, 50];
    let result = sum(&values);
    println!("sum = {}", result);
}