fn main() {
    {
        let s = String::from("hello");
        println!("{}", s);
    } // ここで s がスコープを抜ける

    // println!("{}", s); // コンパイルエラー：s はすでに無効
}