fn main() {
    let gain = 4;
    let adjust = |value: i32| value * gain;

    println!("{}", adjust(10));
    println!("gain = {}", gain);
}