fn print_text(s: String) {
    println!("{}", s);
}

fn main() {
    let title = String::from("Rust");

    print_text(title);

    // コンパイルエラー
    println!("{}", title);
}