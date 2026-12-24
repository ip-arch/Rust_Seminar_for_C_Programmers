fn main() {
    let students = [
        (101, 88.5, "Sato"),
        (102, 76.0, "Suzuki"),
        (103, 92.5, "Tanaka"),
    ];

    println!("学籍番号: {}", students[0].0);
    println!("点数: {}", students[0].1);
    println!("氏名: {}", students[0].2);
}