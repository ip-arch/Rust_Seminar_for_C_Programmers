fn to_label(score: u32) -> String {
    format!("{}点", score)
}

fn main() {
    let score_a: Option<u32> = Some(90);
    let score_b: Option<u32> = None;

    let label_a = score_a.map(to_label);
    let label_b = score_b.map(to_label);

    println!("{:?}", label_a); // Some("90点")
    println!("{:?}", label_b); // None
}