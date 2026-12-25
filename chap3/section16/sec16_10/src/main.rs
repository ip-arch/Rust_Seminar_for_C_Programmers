struct Counter {
    value: u32,
}
impl Counter {
    fn new(start: u32) -> Self {
        Self {
            value: start,
        }
    }
}

fn main() {
    let c = Counter::new(10);
    println!("{}", c.value);
}