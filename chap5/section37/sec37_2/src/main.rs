fn main() {
    let values = [10, 20, 30];
    let mut it = values.iter();
    println!("{:?}", it.next());
    println!("{:?}", it.next());
    println!("{:?}", it.next());
    println!("{:?}", it.next());
}