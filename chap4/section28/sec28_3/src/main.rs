fn sum_values(values: &[i32]) -> i32 {
    let mut sum = 0;

    for value in values {
        sum += value;
    }

    sum
}

fn main() {
    let array = [10, 20, 30];
    let vector = vec![40, 50, 60];

    println!("array sum  = {}", sum_values(&array));
    println!("vector sum = {}", sum_values(&vector));
}