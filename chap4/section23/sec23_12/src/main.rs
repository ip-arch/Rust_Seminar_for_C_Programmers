fn main() {
    let names = vec![
        String::from("Alice"),
        String::from("Bob"),
    ];

    for name in &names {
        println!("{}", name);
    }

    // names は引き続き利用できる
    println!("要素数: {}", names.len());
}