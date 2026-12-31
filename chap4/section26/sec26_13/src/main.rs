fn main() {
    let mut scores = vec![60, 70, 80];

    for score in &mut scores {
        *score += 5;
    }

    println!("{:?}", scores);
}