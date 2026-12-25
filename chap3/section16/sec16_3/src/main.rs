struct Student {
    id: u32,
    name: String,
    score: u32,
}

fn main() {
    let s = Student {
        id: 1001,
        name: String::from("Alice"),
        score: 85,
    };
    println!("ID: {}", s.id);
    println!("Name: {}", s.name);
    println!("Score: {}", s.score);
}