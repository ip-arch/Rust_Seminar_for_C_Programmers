fn main() {
    let names = vec![
        String::from("Alice"),
        String::from("Bob"),
    ];

    for name in names {
        println!("{}", name);
    }

    // println!("{:?}", names); // コンパイルエラー
}