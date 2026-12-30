fn main() {
    let value = 123;
    let r = &value;

    println!("value = {}", value);
    println!("reference = {}", r);
    println!("dereference = {}", *r);
}