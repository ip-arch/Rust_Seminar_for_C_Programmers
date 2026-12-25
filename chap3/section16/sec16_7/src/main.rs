struct Student {
    id: u32,
    name: String,
    score: u32,
}

fn print_student(s: &Student) {
    println!("ID: {}", s.id);
    println!("Name: {}", s.name);
    println!("Score: {}", s.score);
}

fn main() {
    let s = {
        let name = String::from("Alice");
        Student {
            id: 1001,
            name,
            score: 85,
        }
    };
    print_student(&s);
}