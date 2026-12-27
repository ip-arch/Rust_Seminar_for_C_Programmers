fn double(n: i32) -> i32 {
    n * 2
}

fn main() {
    let a: Result<i32, &str> = Ok(10);
    let b: Result<i32, &str> = Err("入力エラー");

    let a2 = a.map(double);
    let b2 = b.map(double);

    println!("{:?}", a2);
    println!("{:?}", b2);
}