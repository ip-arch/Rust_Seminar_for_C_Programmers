struct Vec2(f64, f64);

impl Vec2 {
    // 座標を生成する関連関数
    fn new(x: f64, y: f64) -> Self {
        Self(x, y)
    }

    // 2つの座標を加算するメソッド
    fn add(&self, other: &Vec2) -> Self {
        Self(
            self.0 + other.0,
            self.1 + other.1,
        )
    }
}

fn main() {
    let a = Vec2::new(2.0, 3.0);
    let b = Vec2::new(4.0, 5.0);

    let c = a.add(&b);

    println!("({}, {})", c.0, c.1);
}