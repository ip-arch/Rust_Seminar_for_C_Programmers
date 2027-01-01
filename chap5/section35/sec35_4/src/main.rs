use std::rc::Rc;

fn main() {
    let data = Rc::new(10);

    *data = 20; // コンパイルエラー
}