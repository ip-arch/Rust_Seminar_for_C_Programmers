fn main() {
    let score = 85;
    let message = if score >= 80 {
        "合格です"
    } else {
        "不合格です"
    };
    println!("{}", message);
}