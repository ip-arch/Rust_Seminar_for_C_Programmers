fn apply_function(f: fn(i32) -> i32, value: i32) -> i32 {
    f(value)
}

fn main() {
    let double = |x| x * 2;
    println!("{}", apply_function(double, 21));
}