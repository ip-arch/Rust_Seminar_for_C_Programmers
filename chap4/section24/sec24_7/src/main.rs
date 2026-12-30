fn main() {
    let arr1 = [
        String::from("GPIO"),
        String::from("UART"),
    ];

    let arr2 = arr1; // 配列全体がムーブする

    println!("arr2 = {:?}", arr2);
    println!("arr1 = {:?}", arr1); // コンパイルエラー
}