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

fn main() {
    let adc = AdcChannel { value: 512 };
    let digital = DigitalSensor { value: 1 };

    let sensors: [&dyn Sensor; 2] = [
        &adc,
        &digital,
    ];

    for sensor in sensors {
        println!("raw = {}", sensor.read_raw());
    }
}