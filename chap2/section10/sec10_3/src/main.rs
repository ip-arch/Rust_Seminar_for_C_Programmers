fn main() {
    let s = "  Hello, Rust!  \n";
    let trimmed = s.trim_end();
    println!("[{}]", trimmed);
}