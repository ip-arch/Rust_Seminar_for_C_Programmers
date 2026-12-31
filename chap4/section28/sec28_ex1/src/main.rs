fn main() {
    let data = [10, 20, 30, 40, 50, 60];

    let mid = &data[2..5];
    let mid2 = &data[2..=4];

    println!("len = {}, mid = {:?}", mid.len(), mid);
    println!("mid2 = {:?}", mid2);
}