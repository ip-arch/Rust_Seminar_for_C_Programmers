fn main() {
    let mut count = 0;
    loop {
        count += 1;
        println!("外側: {}", count);
        loop {
            println!("  内側");
            break;
        }
        if count == 3 {
            break;
        }
    }
}