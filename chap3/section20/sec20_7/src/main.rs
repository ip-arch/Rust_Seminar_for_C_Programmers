fn main() {
    let scores = vec![60, 70, 80];
    for s in &scores {
        println!("score = {}", s);
    }
    println!("scores = {:?}", scores);
}