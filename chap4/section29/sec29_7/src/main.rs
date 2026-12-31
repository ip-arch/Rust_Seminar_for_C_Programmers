fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}
fn main() {
    let result;

    {
        let a = String::from("Rust");
        let b = String::from("Programming");

        result = longest(&a, &b);
    }

    println!("{}", result);
}