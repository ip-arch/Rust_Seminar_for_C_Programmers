#[derive(Debug)]
enum Light {
    Red,
    Yellow,
    Green,
}

impl Light {
    fn is_go(&self) -> bool {
        match self {
            Light::Green => true,
            _ => false,
        }
    }
}

fn main() {
    let signal = Light::Green;
    if signal.is_go() {
        println!("進行可");
    } else {
        println!("停止または注意");
    }
}