fn main() {
    let s1 = "apple";
    let s2 = "banana";

    println!("{}", s1 == "apple"); // true（内容が同じ）
    println!("{}", s1 < s2);       // true（辞書順で 'a' < 'b'）
    println!("{}", "あ" < "い");   // true（UTF-8のバイト列の辞書順）
}
