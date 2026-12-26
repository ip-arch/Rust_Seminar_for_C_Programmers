fn main() {
    let a: Option<u32> = Some(90);
    let score = a.unwrap();
    println!("score = {}", score);
}