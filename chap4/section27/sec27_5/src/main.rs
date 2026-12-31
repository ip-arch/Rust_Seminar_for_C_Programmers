fn main() {
    let mut count = 10;

    let r = &mut count;

    count += 1;  // E0503

    *r += 1;
    println!("{}", r);
}