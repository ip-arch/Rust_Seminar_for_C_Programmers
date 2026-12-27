fn main() {
    let port_ok: Result<u16, &str> = Ok(3000);
    let port_err: Result<u16, &str> = Err("parse error");

    println!("port_ok  = {}", port_ok.unwrap_or(8080));
    println!("port_err = {}", port_err.unwrap_or(8080));
}