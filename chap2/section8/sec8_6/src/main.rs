fn main() {
    let a: u8 = 0b1100_1010;
    let b: u8 = 0b1010_0101;

    println!("a & b = {:08b}", a & b);
    println!("a | b = {:08b}", a | b);
    println!("a ^ b = {:08b}", a ^ b);
    println!("!a    = {:08b}", !a);

    println!("a << 1 = {:08b}", a << 1);
    println!("a >> 1 = {:08b}", a >> 1);
}