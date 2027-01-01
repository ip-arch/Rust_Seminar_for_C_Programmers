fn wrap<T>(value: T) -> (T,) {
    (value,)
}

fn main() {
    let a = wrap(10u8);          // T = u8
    let b = wrap("sensor");     // T = &str
    let c = wrap::<i32>(20);     // T = i32 と明示
    println!("{:?}, {:?}, {:?}", a, b, c);
}