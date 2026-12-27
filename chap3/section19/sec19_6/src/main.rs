fn main() {
    let result: Result<i32, &str> = Ok(42);
    let n = result.unwrap();

    println!("{}", n);
}