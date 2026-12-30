fn sum_values(values: &Vec<i32>) -> i32 {
    let mut total = 0;

    for value in values {
        total += *value;
    }

    total
}

fn main() {
    let numbers = vec![10, 20, 30, 40];

    let total = sum_values(&numbers);

    println!("total = {}", total);
    println!("count = {}", numbers.len());
}