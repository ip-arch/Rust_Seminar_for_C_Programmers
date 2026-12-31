fn main() {
    let s = "Rust入門";

    let mut end = s.len();
    let mut count = 0;

    for (index, _) in s.char_indices() {
        if count == 5 {
            end = index;
            break;
        }
        count += 1;
    }

    println!("end = {}, s[..end] = {}", end, &s[..end]);
}