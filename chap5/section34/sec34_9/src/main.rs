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

fn create_sensor() -> impl Sensor {
    AdcChannel { value: 512 }
}

fn main() {
    let sensor = create_sensor();
    println!("raw = {}", sensor.read_raw());
}