struct Student {
    id: u32,
    name: String,
    score: u32,
}

fn main() {
    let mut s = Student {
        id: 1001,
        name: String::from("Alice"),
        score: 85,
    };
    s.score = 95;
    println!("{}: {}", s.name, s.score);
}