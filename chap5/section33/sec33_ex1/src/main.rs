#[derive(Debug)]
struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    fn swap(&mut self) {
        std::mem::swap(&mut self.first, &mut self.second);
    }
}

fn main() {
    let mut p_num = Pair { first: 10, second: 20 };
    p_num.swap();
    println!("p_num = {:?}", p_num);

    let mut p_str = Pair { first: "RX", second: "TX" };
    p_str.swap();
    println!("p_str = {:?}", p_str);
}