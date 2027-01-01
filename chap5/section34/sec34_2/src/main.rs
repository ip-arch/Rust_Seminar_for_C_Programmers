trait Resettable {
    fn reset(&mut self);
}

struct Counter {
    count: u32,
}

impl Resettable for Counter {
    fn reset(&mut self) {
        self.count = 0;
    }
}

fn main() {
    let mut counter = Counter { count: 42 };

    println!("before = {}", counter.count);

    counter.reset();

    println!("after  = {}", counter.count);
}