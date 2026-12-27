fn main() {
    let n: i32 = "abc".parse().expect("整数として解釈できません");
    println!("{}", n);
}