fn sum_slice(slice: &[i32]) -> i32 {
    let mut total = 0;
    for &x in slice {
        total += x;
    }
    total
}

fn main() {
    let a = [10, 20, 30];
    let b = [5, 10, 15, 20, 25];
    println!("aの合計: {}", sum_slice(&a));
    println!("bの合計: {}", sum_slice(&b));
}