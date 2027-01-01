#[derive(Debug)]
enum SensorReading<T> {
    Valid(T),
    Timeout,
}

fn show(reading: SensorReading<f32>) {
    match reading {
        SensorReading::Valid(value) => println!("value={}", value),
        SensorReading::Timeout => println!("timeout"),
    }
}

fn main() {
    show(SensorReading::Valid(25.5f32));
    show(SensorReading::Timeout);
}