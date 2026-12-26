fn format_discount(rate: u32) -> String {
    format!("{}%引き", rate)
}

fn main() {
    let discount_a: Option<u32> = Some(10);
    let discount_b: Option<u32> = None;

    let label_a = discount_a.map(format_discount);
    let label_b = discount_b.map(format_discount);

    println!("{:?}", label_a);
    println!("{:?}", label_b);
}
