fn main() {
    let mut numbers = Vec::with_capacity(5);

    println!(
        "len = {}, capacity = {}",
        numbers.len(),
        numbers.capacity()
    );
    let mut old_cap = numbers.capacity();
    loop {
        numbers.push(10);
        numbers.push(20);

        println!(
            "len = {}, capacity = {}",
            numbers.len(),
            numbers.capacity()
        );
        if numbers.capacity() != old_cap {
            break;
        }
        old_cap = numbers.capacity();
    }
}