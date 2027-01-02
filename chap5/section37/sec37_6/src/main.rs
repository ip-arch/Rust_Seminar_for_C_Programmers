fn main() {
    let mut buf = [10u16, 20, 30];
    for x in buf.iter_mut() {
        *x += 5;
    }
    println!("buf = {:?}", buf);
}