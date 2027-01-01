use rand::RngExt;

fn main() {
    let mut rng = rand::rng();
    let value: u32 = rng.random_range(1..=100);

    println!("value = {}", value);
}