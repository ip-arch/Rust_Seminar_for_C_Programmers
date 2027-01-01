fn show<T: std::fmt::Debug>(items: &[T]) {
    println!("{:?}", items);
}

fn main() {
    let a = [1u8, 2];
    let b = [3u8, 4, 5, 6];
    show(&a);
    show(&b);
}
