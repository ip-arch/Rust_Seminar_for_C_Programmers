struct Color(u8, u8, u8);
fn main() {
    let bg = Color(255, 255, 255);
    println!("R = {}", bg.0);
    println!("G = {}", bg.1);
    println!("B = {}", bg.2);
}