fn main() {
    let a: Option<String> = Some("Alice".to_string());
    let b: Option<String> = None;

    let person_a = a.unwrap_or("Zombie".to_string());
    let person_b = b.unwrap_or("Zombie".to_string());

    println!("person_a = {}", person_a);
    println!("person_b = {}", person_b);
    
    println!("a = {:?}", a);
}