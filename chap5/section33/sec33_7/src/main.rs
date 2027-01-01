struct Reading<T> {
    value: T,
}

impl<T> Reading<T> {
    fn new(value: T) -> Self {
        Self { value }
    }
}

impl Reading<u16> {
    fn is_max(&self) -> bool {
        self.value == u16::MAX
    }
}

fn main() {
    let adc = Reading::new(65535u16);
    println!("{}", adc.is_max());
    let _label = Reading::new("temperature");
    // _label.is_max(); // エラー：Reading<&str>にはない
}