use std::cell::RefCell;

fn main() {
    let value = RefCell::new(10);

    let mut a = value.borrow_mut(); // 1回目の借用開始
    *a += 20;
    drop(a); // ← ここで a がスコープを抜け、借用が返却される

    let mut b = value.borrow_mut(); // 返却済みなので2回目もOK
    *b += 30;

    println!("{}", *b); // 30 と表示される
}