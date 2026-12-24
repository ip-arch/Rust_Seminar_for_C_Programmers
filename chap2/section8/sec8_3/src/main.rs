fn main() {
    let x = f64::NAN;
    let y = f64::INFINITY;
    println!("x = {}, y = {}", x, y);
    println!("x == x : {}", x == x);
    println!("x != x : {}", x != x); 
    println!("x < 1.0 : {}", x < 1.0);
    println!("x > 1.0 : {}", x > 1.0);
    println!("x.is_nan() : {}", x.is_nan());
}