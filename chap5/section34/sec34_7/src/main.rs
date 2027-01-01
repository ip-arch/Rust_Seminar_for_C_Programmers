struct Holder<T> {
    value: T,
}

impl<T: std::fmt::Display> Holder<T> {
    fn show(&self) {
        println!("value = {}", self.value);
    }
}

fn main() {
    let adc = Holder { value: 1023u16 };
    let name = Holder { value: "ADC0" };

    adc.show();
    name.show();
}