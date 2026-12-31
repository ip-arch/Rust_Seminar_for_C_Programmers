// コンパイルエラーになる例
fn pick(cond: bool, x: &str, y: &str) -> &str {
    if cond { x } else { y }
}

fn main() {}