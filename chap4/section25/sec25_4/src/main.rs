fn main() {
    let s = String::from("hello");
    let r = &s;

    let t = *r; // コンパイルエラー
    println!("{}", t);
}