fn main() {
    // 空のベクタを作る
    let mut v1 = Vec::new();
    v1.push(1);
    v1.push(2);
    // 初期値を指定して作る
    let v2 = vec![10, 20, 30];
    // 同じ値を指定した個数だけ格納する
    let zeros = vec![0; 4];
    println!("v1 = {:?}", v1);
    println!("v2 = {:?}", v2);
    println!("zeros = {:?}", zeros);
}