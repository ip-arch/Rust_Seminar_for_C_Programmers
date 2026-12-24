fn main() {
    let a = String::from("foo");
    let b = String::from("bar");
    let c = a + &b;
    println!("c = {}", c);
    println!("b = {}", b);
    println!("a = {}", a);
}