fn clamp_score(score: i32) -> i32 {
    if score < 0 {
        return 0;
    }
    if score > 100 {
        return 100;
    }
    score
}

fn main() {
    println!("{}", clamp_score(-5));
    println!("{}", clamp_score(72));
    println!("{}", clamp_score(120));
}