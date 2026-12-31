fn main() {
    let mut count = 10;

    let r = &mut count;

    *r += 1;

    println!("{}", r);
}