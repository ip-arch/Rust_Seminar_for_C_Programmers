fn main() {
    let message = String::from("Hello, Rust!");

    let print_once = || {
        println!("{}", message);
        drop(message);
    };

    print_once();
    // print_once(); // 2回目は呼び出せない
}