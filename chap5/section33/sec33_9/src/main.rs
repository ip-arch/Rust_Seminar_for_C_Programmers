#[derive(Debug)]
struct Frame<const N: usize> {
    data: [u8; N],
}

fn main() {
    let short = Frame { data: [0xAA, 0x55] };
    let long = Frame { data: [0u8; 4] };
    println!("{:?}", short);
    println!("{:?}", long);
}