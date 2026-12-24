fn main() {
    let mut label = String::from("Seminar: ");
    label.push_str("Chapter 9");
    let report = format!("【完了】{}", label);
    println!("label : {}", label);
    println!("report: {}", report);
}