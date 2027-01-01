fn identity<T>(value: T) -> T {
    value
}

fn first_ref<T>(slice: &[T]) -> Option<&T> {
    slice.first()
}

fn main() {
    let n = identity(42u16);
    let s = identity("UART");
    let adc = [100u16, 200, 300];
    println!("n={}, s={}, first={:?}", n, s, first_ref(&adc));
}