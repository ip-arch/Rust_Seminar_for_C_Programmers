fn find_score(id: u32) -> Option<u32> {
    match id {
        1 => Some(90),
        2 => Some(75),
        _ => None,
    }
}

fn main() {
    match find_score(1) {
        Some(score) => println!("スコア: {}", score),
        None => println!("該当データなし"),
    }
    match find_score(99) {
        Some(score) => println!("スコア: {}", score),
        None => println!("該当データなし"),
    }
}