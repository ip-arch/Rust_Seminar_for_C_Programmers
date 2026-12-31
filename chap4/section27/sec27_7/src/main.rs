fn main() {
    let mut count = 10;

    let r = &mut count;
    *r += 5;

    // r の最後の利用が終了
    count += 1;

    println!("{}", count);
}