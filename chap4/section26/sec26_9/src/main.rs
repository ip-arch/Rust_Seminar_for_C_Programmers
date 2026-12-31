fn add_bonus(scores: &mut Vec<u32>) {
    for score in scores {
        *score += 5;
    }
}

fn main() {
    let mut scores = vec![60, 70, 80];

    add_bonus(&mut scores);

    println!("{:?}", scores);
}
