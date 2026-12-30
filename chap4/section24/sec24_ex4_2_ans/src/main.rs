fn main() {
    let a = Some(String::from("Rust"));
    let b = a.clone();

    println!("a = {:?}", a);
    println!("b = {:?}", b);
}