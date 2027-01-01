fn larger<T: PartialOrd>(a: T, b: T) -> T {
    if a >= b {
        a
    } else {
        b
    }
}

fn main() {
    println!("max = {}", larger(120u16, 80u16));
    println!("max = {}", larger(12.5f32, 18.2f32));
}