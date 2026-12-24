fn main() {
    let s = "123";
    let num: i32 = s.parse().expect("整数に変換できません");
    println!("num = {}", num);
    println!("num * 2 = {}", num * 2);
}