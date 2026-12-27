fn main() {
    let result: Result<i32, &str> = Err("error");
    let n = result.unwrap();

    println!("{}", n);
}