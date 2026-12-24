fn print_len(s: &str) {
    println!("len = {}", s.len());
}

fn main() {
    let title = String::from("Chapter 14");
    print_len(&title);
    println!("still usable: {}", title);
}