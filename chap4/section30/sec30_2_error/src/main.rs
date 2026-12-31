fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}

fn main() {
    let s1 = String::from("Rust");

    let result;

    {
        let s2 = String::from("Programming");
        result = longest(&s1, &s2);
    }

    println!("longest = {}", result);
}