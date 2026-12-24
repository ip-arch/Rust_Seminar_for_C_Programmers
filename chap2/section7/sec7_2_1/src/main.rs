use std::hint::black_box;

fn main() {
    let mut x: u8 = black_box(128);
    let y: u8 = black_box(64);

    x = x + y;

    println!("x + y = {}", x + y);
}