fn main() {
    let condition = true;
    let x = if condition {
        5
    } else {
        "six"
    };
    println!("x = {}", x);
}