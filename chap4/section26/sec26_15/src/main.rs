fn main() {
    let x = 10;
    let r = &mut x;

    *r += 1;
}