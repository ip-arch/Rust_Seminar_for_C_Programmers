fn main() {
    let mut s = String::from("first");

    let t = s; // s から t へムーブ

    println!("t = {}", t);

    s = String::from("second"); // s に新しい値を代入

    println!("s = {}", s);
}