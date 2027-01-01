#[derive(Debug)]
enum SensorReading<T> {
    Valid(T),
    Timeout,
}

fn main() {
    let a = SensorReading::Valid(512u16);
    let b: SensorReading<u16> = SensorReading::Timeout;

    match a {
        SensorReading::Valid(v) => println!("ADC={}", v),
        SensorReading::Timeout => println!("timeout"),
    }
    println!("{:?}", b);
}