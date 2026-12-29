fn main() {
    let s1 = String::from("hello");

    let s2 = s1.clone(); // 独立した複製を作る

    println!("{} / {}", s1, s2);
}