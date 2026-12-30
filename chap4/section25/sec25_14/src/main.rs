fn main() {
    let s = String::from("hello");
    let r = &s;

    println!("length = {}", r.len());
}