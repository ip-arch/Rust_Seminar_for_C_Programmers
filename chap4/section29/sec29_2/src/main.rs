fn main() {
    let mut x = 42;
    let r = &x;
    println!("{}", r);
    x = 100;
    println!("{}", x);
}