fn sum_values(values: &[i32]) -> i32 {
    let mut total = 0;

    for value in values {
        total += *value;
    }

    total
}

fn main() {
    let numbers = vec![10, 20, 30, 40];
    let fixed = [1, 2, 3];

    println!("Vec total = {}", sum_values(&numbers));
    println!("array total = {}", sum_values(&fixed));
}