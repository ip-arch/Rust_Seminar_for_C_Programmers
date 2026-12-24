fn main() {
    let mut count = 0;
    loop {
        count += 1;
        if count % 3 == 0 {
            continue;
        }
        println!("{}", count);
        if count == 10 {
            break;
        }
    }
}