mod sensor {
    pub fn read_temperature() -> i32 {
        25
    }
}

fn main() {
    let temp = sensor::read_temperature();
    println!("temperature = {}", temp);
}