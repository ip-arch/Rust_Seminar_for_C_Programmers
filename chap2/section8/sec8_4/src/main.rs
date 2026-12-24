fn main() {
    let score = 85;
    let passed = score >= 60 && score <= 100;
    let is_failing = !(score >= 60);
    println!("score = {}, passed = {}, is_failing = {}", 
        score, passed, is_failing);
}
