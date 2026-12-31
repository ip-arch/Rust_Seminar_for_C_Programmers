fn select_key<'a, 'b>(
    key: &'a str,
    hint: &'b str,
) -> &'a str {
    println!("hint = {}", hint);
    key
}

fn main() {
    let key = String::from("BAUD");

    let chosen = {
        let temp_hint = String::from("115200");
        select_key(&key, &temp_hint)
    };

    println!("chosen = {}", chosen);
}