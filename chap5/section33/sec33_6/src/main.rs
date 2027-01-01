#[derive(Debug)]
struct Pair<T, U> {
    first: T,
    second: U,
}

impl<T, U> Pair<T, U> {
    fn new(first: T, second: U) -> Self {
        Self { first, second }
    }

    fn first(&self) -> &T {
        &self.first
    }

    fn into_second(self) -> U {
        self.second
    }
}

fn main() {
    let sample = Pair::new("ch0", 1023u16);
    println!("first={}, sample={:?}", sample.first(), sample);
    let value = sample.into_second();
    println!("value={}", value);
    // println!("{:?}", sample); // エラー：sampleは消費済み
}