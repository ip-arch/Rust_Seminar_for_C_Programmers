fn increment(n: &mut u32) {
    *n += 1;
}

fn main() {
    let mut count = 0;

    for _ in 0..3 {
        increment(&mut count);
    }

    println!("count = {}", count);
}