fn main() {
    let mut count = 0u32;

    let mut inc = || {
        count += 1;
        count
    };

    // クロージャへの可変参照を作成して呼び出す
    let mut_ref = &mut inc;
    println!("1st = {}", mut_ref());
    println!("2nd = {}", mut_ref());

    println!("final = {}", count);
}