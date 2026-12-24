fn main() {
    let mut n = 0;
    let result = loop {
        n += 1;
        if n * n > 100 {
            break n;
        }
    };
    println!("条件を満たす最初の整数: {}", result);
}