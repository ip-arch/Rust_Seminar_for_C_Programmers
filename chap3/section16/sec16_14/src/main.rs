struct Student {
    name: &str,
}
fn main() {
    let mut s : Student =  
        Student {
               name: "Alice"
        };
    println!("{}", s.name);
}