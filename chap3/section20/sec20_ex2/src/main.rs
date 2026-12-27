fn main() {
    let states = vec!["init", "run", "stop"];

    for idx in [0usize, 5usize] {
        match states.get(idx) {
            Some(s) => println!("[{}] = {}", idx, s),
            None => println!("[{}] は範囲外です", idx),
        }
    }
}