fn add_bonus(scores: &mut Vec<i32>, bonus: i32) {
    for score in scores {
        *score += bonus;
    }
}

fn main() {
    let mut scores = vec![60, 70, 80];

    add_bonus(&mut scores, 10);

    println!("scores = {:?}", scores);
}