#[derive(Debug)]
enum DivError { DivideByZero, Overflow }

fn divide(a: i32, b: i32) -> Result<i32, DivError> {
    if b == 0 {
        Err(DivError::DivideByZero)
    } else if a == i32::MIN && b == -1{
        Err(DivError::Overflow)
    } else {
        Ok(a / b)
    }
}

fn main() {
    for (a, b) in [(10, 2), (10, 0), (i32::MIN, -1)] {
        match divide(a, b) {
            Ok(v) => println!("{} / {} = {}", a, b, v),
            Err(msg) => println!("{} / {} -> {:?}", a, b, msg),
        }
    }
}