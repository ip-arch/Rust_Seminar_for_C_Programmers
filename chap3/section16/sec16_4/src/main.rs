struct Student {
    id: u32,
    name: String,
    score: u32,
}

fn main() {
    let id = 1001;
    let name = String::from("Alice");
    let score = 85;
    let s = Student {
        id,
        name,
        score,
    };
    println!("{}: {} ({})", s.id, s.name, s.score);
}