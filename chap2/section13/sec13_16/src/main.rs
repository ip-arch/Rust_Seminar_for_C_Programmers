fn main() {
    let students = [
        (101, 88.5, "Sato"),
        (102, 76.0, "Suzuki"),
        (103, 92.5, "Tanaka"),
    ];
    for (id, score, name) in students {
        println!("{}: {} {}点", id, name, score);
    }
}