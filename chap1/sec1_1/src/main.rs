fn main() {
    let mut v = vec![1, 2, 3];   // 可変長の配列
    let first = &v[0];           // 先頭要素を参照
    v.push(4);                   // 要素を追加
    println!("{}", first);
}