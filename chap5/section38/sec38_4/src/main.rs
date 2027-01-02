fn first_value(values: &[u16]) -> Result<u16, &'static str> {
    values.first()
        .copied()
        .ok_or("buffer is empty")
}

fn main() {
    println!("{:?}", first_value(&[10, 20, 30]));
    println!("{:?}", first_value(&[]));
}