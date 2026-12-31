fn main() {
    let mut x = 10;

    let r1 = &mut x;
    let r2 = r1;

    *r2 += 1;

    // println!("{}", r1); // コンパイルエラー

    println!("x = {}", x);
}