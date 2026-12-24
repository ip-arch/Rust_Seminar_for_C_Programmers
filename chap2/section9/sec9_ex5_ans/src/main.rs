fn print_message(message: &str) {
    println!("{}",message);
}
fn main() {
    let s1 = String::from("Rust");
    let s2 = "C language";
    print_message(&s1); // String は & を付けて &str として貸す
    print_message(s2); // 文字列リテラルは最初から &str
    println!("s1: {}", s1); // 所有権は移動していないので、まだ使える
}