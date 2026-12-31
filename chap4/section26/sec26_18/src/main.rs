fn main() {
    let mut x = 10;

    let r = &mut x;
    x += 5;
    *r += 5;

    println!("x = {}", x);
}