struct Student {
    id: u32,
    name: String,
    score: u32,
}
fn main() {
    let mut s = {
        let name = String::from("Alice");
        Student {
            id: 1001,
            name,
            score: 85,
        }
    };
    s.score += 10;
    println!("{}: {}", s.name, s.score);
}