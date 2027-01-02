fn main() {
    let mut n = 0;
    let mut f = move || { n += 1; n };
    let a = f();
    let b = f();
    println!("{} {} {}", a, b, n); // 1 2 0
}