fn main() {
    let scores = vec![90, 75, 88];

    // インデックスによる参照
    println!("scores[1] = {}", scores[1]);

    // getによる参照
    match scores.get(1) {
        Some(v) => println!("get(1) = {}", v),
        None => println!("get(1) は範囲外"),
    }

    // 範囲外のインデックス
    match scores.get(10) {
        Some(v) => println!("get(10) = {}", v),
        None => println!("get(10) は範囲外"),
    }
}