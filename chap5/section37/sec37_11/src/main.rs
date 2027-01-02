fn main() {
    let adc = [100, 200, 300, 400];
    for (index, value) in adc.iter().enumerate().take(3) {
        println!("ch{} = {}", index, value);
    }
}