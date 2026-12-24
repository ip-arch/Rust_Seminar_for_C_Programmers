fn main() {
    let number = 3;
    let message = match number {
        1 => "one",
        2 => "two",
        3 => "three",
        _ => "other",
    };
    println!("{}", message);
}