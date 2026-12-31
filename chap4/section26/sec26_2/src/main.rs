fn main() {
    let mut message = String::from("UART");

    let r = &mut message;

    r.push_str("_OK");

    println!("r = {}", r);
    println!("message = {}", message);
}