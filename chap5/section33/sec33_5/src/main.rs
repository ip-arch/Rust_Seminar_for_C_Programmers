#[derive(Debug)]
struct Pair<T, U> {
    first: T,
    second: U,
}

fn main() {
    let sample = Pair { first: "ch0", second: 1023u16 };
    println!("{:?}", sample);
}