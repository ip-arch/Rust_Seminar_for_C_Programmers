fn main() {
    let numbers = [10, 20, 30];
    let person = ("Sato", 20, 170.5);

    for i in 0..numbers.len() {
        println!("{}", numbers[i]); // 変数 i で指定できる
    }

    println!("{}", person.0); // 位置を直接書く
    println!("{}", person.1);
    println!("{}", person.2);
}