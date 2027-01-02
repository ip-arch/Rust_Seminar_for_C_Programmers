fn main() {
    let scale = 3;
    let multiply = |value: i32| value * scale;

    println!("{}", multiply(10));
    println!("{}", multiply(20));
    println!("scale = {}", scale);
}