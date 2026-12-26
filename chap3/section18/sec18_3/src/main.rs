fn main() {
    if let Some(score) = find_score(1) {
        println!("スコア: {}", score);
    }
    if let Some(score) = find_score(99) {
        println!("スコア: {}", score);
    }
}

fn find_score(id: u32) -> Option<u32> {
    match id {
        1 => Some(90),
        2 => Some(75),
        _ => None,
    }
}
