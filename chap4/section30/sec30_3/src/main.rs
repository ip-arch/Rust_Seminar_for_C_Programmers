fn first_and_note<'a, 'b>(
    first: &'a str,
    _note: &'b str,
) -> &'a str {
    first
}

fn main() {
    let name = String::from("UART");

    let result = {
        let note = String::from("通信設定");
        first_and_note(&name, &note)
    };

    println!("result = {}", result);
}