#[derive(Debug, Clone, Copy)]
struct Device {
    name: String,
    id: u16,
}

fn main() {
    let d1 = Device {
        name: String::from("Sensor"),
        id: 1,
    };

    let d2 = d1.clone();

    println!("d1 = {:?}", d1);
    println!("d2 = {:?}", d2);
}