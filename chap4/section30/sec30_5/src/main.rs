fn invalid<'a>() -> &'a str {
    let temp = String::from("temporary");
    &temp
}

fn main() {}