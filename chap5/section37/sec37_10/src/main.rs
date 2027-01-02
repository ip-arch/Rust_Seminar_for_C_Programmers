fn main() {
    let data = [120, 640, 800, 300, 1023];
    let selected: Vec<i32> = data.iter().copied()
        .filter(|&v| v >= 500)
        .collect();
    println!("{:?}", selected);
}