use std::rc::Rc;

fn main() {
    let data = Rc::new(String::from("Rust"));

    let a = Rc::clone(&data);
    let b = Rc::clone(&data);

    println!("data = {}", data);
    println!("a = {}", a);
    println!("b = {}", b);

    println!("count = {}", Rc::strong_count(&data));
}