fn main() {
    let adc = [120u16, 640, 800, 300];
    for (index, value) in adc.iter().enumerate().filter(|(_, v)| **v >= 500) {
        println!("index = {}, value = {}", index, value);
    }
}