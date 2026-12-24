fn main() {
    for n in 1..=10 {
        if n % 3 == 0 {
            continue;
        }
        println!("{}", n);
    }
}