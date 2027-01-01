fn larger<T: PartialOrd>(a: T, b: T) -> T {
    if a >= b {
        a
    } else {
        b
    }
}

#[derive(Debug)]
enum EnumItem {
    One,
    Two,
}

fn main() {
    let a = EnumItem :: One;
    let b = EnumItem :: Two;
    println!("max = {:?}", larger(a, b));
}