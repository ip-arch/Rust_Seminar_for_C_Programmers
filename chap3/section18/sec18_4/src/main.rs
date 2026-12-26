fn main() {
    let a: Option<u16> = Some(3000);
    let b: Option<u16> = None;

    let port_a = a.unwrap_or(8080);
    let port_b = b.unwrap_or(8080);

    println!("port_a = {}", port_a);
    println!("port_b = {}", port_b);
}