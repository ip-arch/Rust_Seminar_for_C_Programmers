fn main() {
    let person = ("Sato", 20, 170.5);
    let (name, age, height) = person;

    println!("{} {} {:.1}", name, age, height);
}