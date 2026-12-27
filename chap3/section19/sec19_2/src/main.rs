fn divide(a: i32, b: i32) -> Result<i32, &'static str> {
    if b == 0 {
        Err("0で割ることはできません")
    } else {
        Ok(a / b)
    }
}

fn main() {
    for (a, b) in [(10, 2), (10, 0)] {
        match divide(a, b) {
            Ok(result) => println!("{} / {} = {}", a, b, result),
            Err(msg) => println!("{} / {} のエラー: {}", a, b, msg),
        }
    }
}