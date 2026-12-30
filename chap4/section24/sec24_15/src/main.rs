
fn add_bonus(mut scores: Vec<i32>) -> Vec<i32> {
 /* 各要素に5点加える */
     for score in &mut scores {
        *score += 5;
     }
     scores
 }

fn main() {
    let scores = vec![60, 70];
    let _ = add_bonus(scores.clone());   // エラーは消えるが…

    println!("{:?}", scores);            // [60, 70] のまま。元は変わらない
}