fn main() {
    let mut count = 0;
    'outer: loop {
        count += 1;
        println!("外側: {}", count);
        loop {
            println!("  内側");
            if count == 3 {
                break 'outer;
            }
            break;
        }
    }
    println!("終了しました");
}