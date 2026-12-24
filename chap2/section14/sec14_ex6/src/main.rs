fn main() {
    let num = 10;
    println!("フィボナッチ数は: {}", calc_fibonacci(num) );
}

fn calc_fibonacci(x : i32) -> i32 {
    if x <= 1 {
        return x;
    }
    calc_fibonacci(x - 1) + calc_fibonacci(x - 2)
}