trait Resettable {
    fn reset(&mut self);

    // ここに is_reset() のデフォルト実装を追加する
    fn is_reset(&self) -> bool {
        // 初期状態かどうかを調べる
        self.value() == 0
    }

    fn value(&self) -> u32;
}

struct Counter {
    count: u32,
}

impl Resettable for Counter {
    fn reset(&mut self) {
        self.count = 0;
    }

    fn value(&self) -> u32 {
        self.count
    }
}

fn main() {
    let mut counter = Counter { count: 10 };
    counter.reset();
    println!("初期状態: {}", counter.is_reset());
    println!("カウンタ値: {}", counter.value());

    counter.count = 25;
    println!("変更後の値: {}", counter.value());
    println!("リセット後: {}", counter.is_reset());
    println!("カウンタ値: {}", counter.value());
}