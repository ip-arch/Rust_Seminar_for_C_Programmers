use std::hint::black_box;
fn main() {
    let mut n: u8 = 250;
    // n += black_box(10);
    n = n.saturating_add(10);
    println!("n = {}", n); // 255
}
