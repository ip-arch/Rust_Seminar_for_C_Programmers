fn main() {
    let buf = [10u16, 20, 30];
    let collected: Vec<u16> = buf.into_iter().map(|v| v * 2).collect();
    println!("collected = {:?}", collected);
    println!("buf = {:?}", buf);
}