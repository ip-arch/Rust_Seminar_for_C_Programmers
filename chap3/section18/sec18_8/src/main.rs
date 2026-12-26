fn main() {
    let a: Option<u32> = None;

    let score = a.unwrap();

    println!("score = {}", score);
}