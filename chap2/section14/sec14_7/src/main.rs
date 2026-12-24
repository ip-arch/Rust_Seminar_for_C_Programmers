fn safe_div(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        return 0.0;
    }

    a / b
}

fn main() {
    println!("{}", safe_div(10.0, 2.0));
    println!("{}", safe_div(10.0, 0.0));
}