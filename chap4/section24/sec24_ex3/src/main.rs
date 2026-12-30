fn add_bonus(mut scores: Vec<i32>, bonus: i32) {
    for score in &mut scores {
        *score += bonus;
    }
}

fn main() {
    let mut scores = vec![60, 70, 80];

    add_bonus(scores.clone(), 10);

    println!("scores = {:?}", scores);
}