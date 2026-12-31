fn add_mark(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut message = String::from("Rust");

    let r = &mut message;

    add_mark(&mut *r);
//    add_mark(r); // この書き方でも自動的に再借用される

    r.push('?');

    println!("{}", r);
}