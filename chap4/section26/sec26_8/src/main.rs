fn add_bonus(mut scores: Vec<u32>) {
    for score in &mut scores {
        *score += 5;
    }
}

fn main() {
    let scores = vec![60, 70, 80];

    add_bonus(scores.clone());

    println!("{:?}", scores);
}