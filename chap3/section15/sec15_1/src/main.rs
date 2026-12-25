fn main() {
    let outside = 1;
    {
        let inside = 2;
        println!("inside = {}, outside = {}", inside, outside);
    }
    println!("outside = {}", outside);
    // println!("inside = {}", inside);  // コンパイルエラー
}