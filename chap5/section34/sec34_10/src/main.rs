trait Sensor {
    type Output;

    fn read(&self) -> Self::Output;
}

struct TemperatureSensor {
    value: f32,
}

struct VoltageSensor {
    value: u16,
}

impl Sensor for TemperatureSensor {
    type Output = f32;

    fn read(&self) -> Self::Output {
        self.value
    }
}

impl Sensor for VoltageSensor {
    type Output = u16;

    fn read(&self) -> Self::Output {
        self.value
    }
}

fn main() {
    let temp = TemperatureSensor { value: 25.5 };
    let voltage = VoltageSensor { value: 3300 };

    println!("temperature = {}", temp.read());
    println!("voltage = {}", voltage.read());
}