fn main() {
    let s1 = String::from("hello");
    let s2 = s1; // s1 から s2 へムーブ
    println!("{}", s2);
}