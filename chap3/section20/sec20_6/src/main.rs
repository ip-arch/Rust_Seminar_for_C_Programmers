fn main() {
    let scores = vec![90, 75, 88];

    if let Some(score) = scores.get(1) {
        println!("点数: {}", score);
    } else {
        println!("指定した要素はありません");
    }
}