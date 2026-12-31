fn process<T: 'static>(_value: T) {
    println!("processed");
}

fn main() {
    let message = String::from("Rust");
    let reference = &message;

    process(reference);
}