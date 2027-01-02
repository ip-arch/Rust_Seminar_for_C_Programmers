fn double_even(s: &str) -> Result<i32, &'static str> {
    let n = s.trim()
        .parse::<i32>()
        .map_err(|_| "not an integer")?;

    if n <= 0 || n % 2 != 0 {
        return Err("not a positive even number");
    }

    n.checked_mul(2)
        .ok_or("overflow")
}

fn main() {
    for input in ["12", "7", "xyz", "2147483646"] {
        println!("{:?}", double_even(input));
    }
}