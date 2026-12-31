fn invalid<'a>() -> &'a String {
    let s = String::from("hello");
    &s
}

fn main() {}