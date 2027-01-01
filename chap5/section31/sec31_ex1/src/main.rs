mod counter;

fn main() {
    let mut c = counter::Counter::new(10);

    c.inc();
    c.inc();

//    let value = c.value; // 直接アクセス

    println!("value = {}", c.value());
}
