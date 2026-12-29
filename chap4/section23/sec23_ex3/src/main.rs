#[derive(Debug)]
struct Sensor {
    name: String,
    code: u8,
}

fn main() {
    let mut s = Sensor {
        name: String::from("TMP102"),
        code: 0x48,
    };

    let name = s.name; // name フィールドをムーブ
    s.name = String::from("BME280"); // s.name に再代入

    println!("name = {}", name);
    println!("code = 0x{:02X}", s.code);
 
    println!("{:?}", s);
}