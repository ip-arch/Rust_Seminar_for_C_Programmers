fn print_summary<T, U>(tag: &T, value: &U)
where
    T: std::fmt::Display,
    U: std::fmt::Debug,
{
    println!("[{}] {:?}", tag, value);
}

fn main() {
    print_summary(&"ADC0", &1023u16);
    print_summary(&"TEMP", &25.5f32);
}