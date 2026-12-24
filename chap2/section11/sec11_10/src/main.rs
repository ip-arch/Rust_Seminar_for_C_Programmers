fn main() {
    let number = 100;
    match number {
        1 => println!("one"),
        2 => println!("two"),
        other => println!("other: {}", other),
    }
}