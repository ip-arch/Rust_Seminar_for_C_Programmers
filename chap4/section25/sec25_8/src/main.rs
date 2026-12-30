struct SensorReading {
    channel: u8,
    raw: u16,
}

fn format_reading(reading: &SensorReading) -> String {
    format!("CH{}: {}", reading.channel, reading.raw)
}

fn main() {
    let reading = SensorReading {
        channel: 0,
        raw: 512,
    };

    let text = format_reading(&reading);

    println!("{}", text);
    println!("raw = {}", reading.raw);
}