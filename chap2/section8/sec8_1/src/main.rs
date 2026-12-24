fn main() {
    let a: i32 = 10;
    let b: i32 = 3;
    println!("整数除算: {} / {} = {} 余り {}", a, b, a / b, a % b);
    println!("整数除算: {} / {} = {} 余り {}", -a, b, -a / b, -a % b);
    println!("実数除算: {} / {} = {:.2}", a, b, a as f64 / b as f64);
    let max_u8: u8 = 255;
    println!("saturating_add: {}", max_u8.saturating_add(1)); // 255
    println!("wrapping_add:   {}", max_u8.wrapping_add(1));   // 0
    println!("checked: {:?}", max_u8.checked_add(10));
}
