trait Sensor {
    fn read_raw(&self) -> u16;
}

struct AdcChannel {
    value: u16,
}

impl Sensor for AdcChannel {
    fn read_raw(&self) -> u16 {
        self.value
    }
}

fn report_sensor(sensor: &impl Sensor) {
    println!("raw = {}", sensor.read_raw());
}

fn main() {
    let adc = AdcChannel { value: 512 };
    report_sensor(&adc);
}