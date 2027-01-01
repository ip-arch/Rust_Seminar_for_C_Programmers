trait Sensor {
    fn read_raw(&self) -> u16;

    fn status(&self) -> &'static str {
        "OK"
    }
}

struct AdcChannel {
    value: u16,
}

impl Sensor for AdcChannel {
    fn read_raw(&self) -> u16 {
        self.value
    }
}

struct BrokenSensor;

impl Sensor for BrokenSensor {
    fn read_raw(&self) -> u16 {
        0
    }

    fn status(&self) -> &'static str {
        "ERROR"
    }
}

fn main() {
    let adc = AdcChannel { value: 512 };
    let broken = BrokenSensor;

    println!(
        "ADC: value={}, status={}",
        adc.read_raw(),
        adc.status()
    );

    println!(
        "Broken: value={}, status={}",
        broken.read_raw(),
        broken.status()
    );
}