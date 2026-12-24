fn min_max(a: i32, b: i32) -> (i32, i32) {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}

fn main() {
    let (min, max) = min_max(10, 20);

    println!("min = {}, max = {}", min, max);
}