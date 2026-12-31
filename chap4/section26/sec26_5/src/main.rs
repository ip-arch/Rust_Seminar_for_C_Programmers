fn main() {
    let mut counter: u32 = 10;
    let p: &mut u32 = &mut counter;

    *p += 5;

    println!("counter = {}", counter);
}