fn main() {
    let mut scores = vec![60, 70, 80];

    for s in &mut scores {
        *s += 5;
    }

    println!("更新後: {:?}", scores);
}