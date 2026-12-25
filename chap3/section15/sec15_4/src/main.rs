fn main() {
    let a = 80;
    let b = 100;
    let average = {
        let total = a + b;
        total / 2
    };
    println!("average = {}", average);
}