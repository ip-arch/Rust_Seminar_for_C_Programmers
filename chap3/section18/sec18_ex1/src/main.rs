fn divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}

fn main() {
    let pairs = [(10, 2), (10, 0)];
    for (a, b) in pairs {
        match divide(a, b) {
            Some(result) => println!("{} / {} = {}", a, b, result),
            None => println!("{} / {} は計算できません", a, b),
        }
    }
}