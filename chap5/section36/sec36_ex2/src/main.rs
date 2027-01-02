fn main() {
    let mut sum = 0;

    let mut add = |value: i32| {
        sum += value;
        sum
    };

    println!("{}", add(10));
    println!("{}", add(20));
    println!("{}", add(5));
}