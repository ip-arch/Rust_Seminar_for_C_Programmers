fn main() {
    let success: Result<i32, &str> = Ok(100);
    let failure: Result<i32, &str> = Err("error");

    println!("{:?}", success.ok());
    println!("{:?}", failure.ok());
}