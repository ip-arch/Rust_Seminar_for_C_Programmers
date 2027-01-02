fn main() {
    let words = vec![String::from("red"), String::from("blue")];
    for word in words.into_iter() {
        println!("{}", word);
    }
    // println!("{:?}", words); // エラー：wordsは移動済み
}