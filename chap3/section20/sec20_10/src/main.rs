fn main() {
    let mut scores = vec![60, 70, 80];

    for s in &mut scores {
        scores.push(*s);
    }

    println!("更新後: {:?}", scores);
}