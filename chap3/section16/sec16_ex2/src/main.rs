struct Vec2(f64, f64);

fn manhattan_distance(a: &Vec2, b: &Vec2) -> f64 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

fn main() {
    let a = Vec2(2.0, 3.0);
    let b = Vec2(5.0, 7.0);

    let d = manhattan_distance(&a, &b);

    println!("マンハッタン距離: {}", d);
}