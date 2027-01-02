fn main() {
    let evens: Vec<i32> = (0..10).filter(|x| x % 2 == 0).collect();
    let squares = (1..=4).map(|x| x * x).collect::<Vec<_>>();
    println!("evens = {:?}", evens);
    println!("squares = {:?}", squares);
}