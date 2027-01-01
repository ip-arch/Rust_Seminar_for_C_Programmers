use std::cell::RefCell;

fn main() {
    let value = RefCell::new(10);

    let a = value.borrow_mut();
    let b = value.borrow_mut(); // 実行時にパニック

    println!("{} {}", *a, *b);
}