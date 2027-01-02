fn apply<F>(f: F, value: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    f(value)
}

fn main() {
    let offset = 5;
    let result = apply(|x| x + offset, 10);
    println!("result = {}", result);
}