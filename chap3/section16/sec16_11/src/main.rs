struct Counter {
    value: u32,
}
impl Counter {
    fn new(start: u32) -> Self {
        Self {
            value: start,
        }
    }
    fn inc(&mut self) {
        self.value += 1;
    }
    fn value(&self) -> u32 {
        self.value
    }
}
fn main() {
    let mut c = Counter::new(0);
    c.inc();
    c.inc();
    println!("value = {}", c.value());
}