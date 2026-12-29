fn main() {
    let mut names = vec![
        String::from("Alice"),
        String::from("Bob"),
    ];

    let last = names.pop();

    println!("取り出した要素: {:?}", last);
    println!("残りの要素: {:?}", names);
}