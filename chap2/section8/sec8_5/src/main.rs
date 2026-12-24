fn check() -> bool {
    println!("check() が呼び出されました");
    true
}

fn main() {
    let a = false && check();
    println!("a = {}", a);

    let b = true || check();
    println!("b = {}", b);

    let c = true && check();
    println!("c = {}", c);
}