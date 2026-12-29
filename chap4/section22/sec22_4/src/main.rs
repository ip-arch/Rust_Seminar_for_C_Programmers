fn main() {
    let x = 10;
    let y = x;

    println!("x = {}, y = {}", x, y);

    let s1 = String::from("rust");
    let s2 = s1;

    println!("s2 = {}", s2);

    // println!("s1 = {}", s1); // コンパイルエラー
}