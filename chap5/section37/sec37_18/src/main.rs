fn main() {
    let values = [1, 2, 3];
    let mapped = values.iter().map(|x| x * 2);
    let mapped_clone = mapped.clone();
    // ここでは要素ごとの計算はまだ実行されない
    let result: Vec<_> = mapped.collect();
    println!("values = {:?}, mapped = {:?}, result = {:?}", values, mapped_clone, result);
}