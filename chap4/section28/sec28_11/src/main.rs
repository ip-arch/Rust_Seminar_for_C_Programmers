fn main() {
    let data = [10, 20, 30, 40];

    match data.get(1..5) {
        Some(part) => println!("{:?}", part),
        None => println!("範囲が不正です"),
    }
}