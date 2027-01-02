fn main() {
    let mut count = 0u32;

    let mut inc = || {
        count += 1;
        count
    };

    println!("1st = {}", inc());
    println!("2nd = {}", inc());

    drop(inc);
    println!("final = {}", count);
}