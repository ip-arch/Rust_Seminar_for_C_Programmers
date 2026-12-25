fn main() {
    let base = 100;
    let result = {
        let tax = base / 10;
        base + tax;
    };
    println!("result = {:?}", result);
}