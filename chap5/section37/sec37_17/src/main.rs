fn main() {
    let values = [100, 600, 900];
    let count = values.iter().filter(|x| **x >= 500).count();
    println!("values = {:?}, count = {}", values, count);
}