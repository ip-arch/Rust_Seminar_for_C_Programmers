fn process<T: 'static>(_value: T) {
    println!("processed");
}

fn main() {
    let text = String::from("Rust");
    process(text);
}