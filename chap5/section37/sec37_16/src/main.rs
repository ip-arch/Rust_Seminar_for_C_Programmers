fn main() {
    let mut samples = [100u16, 200, 300];
    samples.iter_mut().for_each(|v| *v += 10);
    println!("{:?}", samples);
}