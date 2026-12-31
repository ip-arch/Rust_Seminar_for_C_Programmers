fn first_token<'a>(line: &'a str) -> &'a str {
    match line.find(',') {
        Some(pos) => &line[..pos],
        None => line,
    }
}

fn main() {
    let l = "Hello, Rust";
    let r = first_token(l);
    println!("{}", r);
}