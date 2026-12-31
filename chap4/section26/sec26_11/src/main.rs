fn f(r: &mut i32) { *r += 1; }

fn main() {
    let mut x = 0;
    let r = &mut x;
    f(r);
    f(r); // エラーにならない
    println!("x = {}", x);
}