trait Sensor {
    fn read_raw(&self) -> u16;
}

struct AdcChannel {
    value: u16,
}

struct DigitalSensor {
    value: u16,
}

impl Sensor for AdcChannel {
    fn read_raw(&self) -> u16 {
        self.value
    }
}

impl Sensor for DigitalSensor {
    fn read_raw(&self) -> u16 {
        self.value
    }
}

// 静的ディスパッチ
fn report_static<T: Sensor>(sensor: &T) {
    println!("static = {}", sensor.read_raw());
}

// 動的ディスパッチ
fn report_dynamic(sensor: &dyn Sensor) {
    println!("dynamic = {}", sensor.read_raw());
}

fn main() {
    let adc = AdcChannel { value: 512 };
    let digital = DigitalSensor { value: 1 };

    report_static(&adc);
    report_static(&digital);

    report_dynamic(&adc);
    report_dynamic(&digital);
}