fn main () {
    let mut x = 10;
    let mut y = 20;

    let mut r = &mut x;
    *r += 1;

    r = &mut y;
    *r += 1;

    println!("x = {}, y = {}", x, y);
}