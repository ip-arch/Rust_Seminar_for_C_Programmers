fn split_kv(entry: &str) -> (&str, Option<&str>) {
    match entry.find('=') {
        Some(idx) => (&entry[..idx], Some(&entry[idx + 1..])),
        None => (entry, None),
    }
}

fn main() {
    println!("{:?}", split_kv("BAUD=115200"));
    println!("{:?}", split_kv("RESET"));
}
