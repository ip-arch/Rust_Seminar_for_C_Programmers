fn choose_first<T>(a: T, _b: T) -> T {
    a
}

fn main() {
    let x = choose_first(10u16, 20u16);
    println!("{}", x);
    // choose_first(10u16, "20"); // エラー：引数の型が一致しない
}