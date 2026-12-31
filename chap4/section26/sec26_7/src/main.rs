fn append_suffix(buf: &mut String, suffix: &str) {
    buf.push_str(suffix);
}

fn main() {
    let mut log = String::from("boot");

    append_suffix(&mut log, ": ok");

    println!("log = {}", log);
}