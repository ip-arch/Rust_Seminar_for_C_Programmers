fn main() {
    let scale = 3;
    let multiply = |value: i32| value * scale;

    // クロージャへの不変参照を作成して呼び出す
    let ref_fn = &multiply;
    println!("{}", ref_fn(10));
    println!("{}", ref_fn(20));
}