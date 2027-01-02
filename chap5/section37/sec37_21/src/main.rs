fn main() {
    let empty: [i32; 0] = [];
    let max_val = empty.iter().max(); // None が返る

// 安易に unwrap() すると、空配列が来たときにパニックする
// let x = empty.iter().max().unwrap(); // 実行時パニック！

// 対処：unwrap_or でデフォルト値を指定するか、match / if let で分岐する
    let safe_max = empty.iter().copied().max().unwrap_or(0);
    println!("safe_max = {}, max_val = {:?}", safe_max, max_val); // 0
}