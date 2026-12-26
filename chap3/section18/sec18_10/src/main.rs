fn main() {
    let data = [10, 20, 30, 40];

    println!("{}", data[2]);
    println!("{}", data[10]); // 範囲外なのでパニック
}