fn main() {
    let data = [10, 20, 30, 40, 50];

    let part = &data[2..5];

    println!("{}", part[0]); // 30
    println!("{}", part[1]); // 40
    println!("{}", part[2]); // 50
}