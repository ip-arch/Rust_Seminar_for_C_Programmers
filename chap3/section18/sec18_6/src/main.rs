fn main() {
    let score_a: Option<u32> = Some(90);
    let score_b: Option<u32> = None;

    let label_a = score_a.map(|score| format!("{}点", score));
    let label_b = score_b.map(|score| format!("{}点", score));

    println!("{:?}", label_a);
    println!("{:?}", label_b);
}