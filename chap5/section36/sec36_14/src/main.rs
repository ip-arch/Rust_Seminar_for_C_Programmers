fn apply_twice<F>(mut f: F, start: i32) -> i32
where
    F: FnMut(i32) -> i32,
{
    let value = f(start);
    f(value)
}

fn main() {
    let offset = 5;
    let result = apply_twice(|x| x + offset, 10);
    println!("result = {}", result);
}