fn main() {
    let mut x = 10;
    let r = &mut x;

    println!("変更前: {}", *r);
    *r += 5;
    println!("変更後: {}", *r);
}