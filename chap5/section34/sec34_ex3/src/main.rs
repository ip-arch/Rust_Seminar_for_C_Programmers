trait Sensor {
    type Output;

    fn read(&self) -> Self::Output;
}

struct TemperatureSensor {
    temperature: f64,
}

impl Sensor for TemperatureSensor {
    type Output = f64;

    fn read(&self) -> Self::Output {
        self.temperature
    }
}

struct VoltageSensor {
    voltage: u16,
}

impl Sensor for VoltageSensor {
    type Output = u16;

    fn read(&self) -> Self::Output {
        self.voltage
    }
}

// Sensorを実装した型で、読み取り値がDisplayを実装していれば利用できる
fn show<S: Sensor>(s: &S)
where
    S::Output: std::fmt::Display,
{
    println!("センサー値: {}", s.read());
}

fn main() {
    let temperature = TemperatureSensor {
        temperature: 25.5,
    };

    let voltage = VoltageSensor {
        voltage: 3300,
    };

    show(&temperature);
    show(&voltage);
}