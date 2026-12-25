fn print_student(
    id: u32,
    name: &str,
    score: u32,
) {
    println!("ID: {}", id);
    println!("Name: {}", name);
    println!("Score: {}", score);
}

fn main() {
    print_student(1001, "Alice", 85)
}