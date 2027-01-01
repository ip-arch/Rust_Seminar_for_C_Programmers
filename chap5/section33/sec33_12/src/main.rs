fn take<T>(value: T) -> T {
    value
}

fn inspect<T>(value: &T) {
    let _ = value;
}

fn main() {
    let name = String::from("sensor");
    inspect(&name);            // 借用なので所有権は移らない
    println!("{}", name);

    let moved = take(name);    // Stringの所有権が移る
    println!("{}", moved);
     println!("{}", name); // エラー：ムーブ済み
}