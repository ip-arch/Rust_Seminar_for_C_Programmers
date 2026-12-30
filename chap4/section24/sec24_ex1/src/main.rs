#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone)]
struct Device {
    name: String,
    id: u32,
}

fn main() {
    // Copyを実装したPoint
    let points = vec![
        Point { x: 10, y: 20 },
        Point { x: 30, y: 40 },
    ];

    let first_point = points[0];

    println!("first_point = {:?}", first_point);
    println!("points[0] = {:?}", points[0]);

    // Copyを実装していないDevice
    let devices = vec![
        Device {
            name: String::from("Sensor"),
            id: 1,
        },
        Device {
            name: String::from("Motor"),
            id: 2,
        },
    ];

    // clone()で複製して取り出す
    let first_device = devices[0].clone();

    println!("first_device = {:?}", first_device);
    println!("devices[0] = {:?}", devices[0]);
}