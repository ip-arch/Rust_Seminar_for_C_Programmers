#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let a = Point { x: 10, y: 20 };
    let b = Point { x: 1.5, y: 2.5 };
    println!("{:?}", a);
    println!("{:?}", b);
     let c = Point { x: 10, y: 2.5 }; // 同じTにはできない
}