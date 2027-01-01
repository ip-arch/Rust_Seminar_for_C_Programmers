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

fn report<T: Sensor>(sensor: &T) {
    println!("raw = {}", sensor.read_raw());
}

fn main() {
    let adc = AdcChannel { value: 512 };
    let digital = DigitalSensor { value: 1 };

    report(&adc);
    report(&digital);
}