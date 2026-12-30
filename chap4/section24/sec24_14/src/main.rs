fn print_message(s: &String) {
    println!("{}", s);
}

fn main() {
    let message = String::from("hello");

    print_message(&message);
    println!("{}", message);
}