mod sensor {
    fn read() -> i32 {
        25
    }

    pub fn report() {
        let temp = self::read();
        println!("temperature = {}", temp);
    }
}

fn main() {
    sensor::report();
}