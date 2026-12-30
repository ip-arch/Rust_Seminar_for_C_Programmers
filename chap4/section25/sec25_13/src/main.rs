fn main() {
    let value = 100;
    let r = &value;
    let rr = &r;

    println!("value = {}", value);
    println!("*r = {}", *r);
    println!("**rr = {}", **rr);
}