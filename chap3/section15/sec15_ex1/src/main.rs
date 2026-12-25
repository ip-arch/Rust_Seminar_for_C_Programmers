fn main() {
    let a = 10;
    let b = 25;
    let result = {
        let diff = a - b;
        if diff >= 0 { diff } else { -diff }
    };
    println!("a = {}, b = {}", a, b);
    println!("差の絶対値 = {}", result);
}