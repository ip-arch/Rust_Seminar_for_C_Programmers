fn main() {
    let mut numbers = vec![10, 20, 30];

    // 1. インデックス1の位置に 15 を挿入 -> [10, 15, 20, 30]
    numbers.insert(1, 15);

    // 2. インデックス2の要素（20）を削除して取得 -> [10, 15, 30]
    let removed = numbers.remove(2);
    println!("削除した値: {}", removed); // 20

    // 3. 30 が含まれているか確認（参照 &30 を渡す）
    if numbers.contains(&30) {
        println!("30が含まれています");
    }
    println!("numbers: {:?}", numbers);
    // 4. 全要素を削除 -> []
    numbers.clear();
    println!("clear後の長さ: {}", numbers.len()); // 0
}