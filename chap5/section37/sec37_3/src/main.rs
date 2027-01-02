fn main() {
    let values = [1, 2, 3];
    let mut doubled = values.iter().map(|x| {
        println!("map: {}", x);
        x * 2
    });
    println!("iterator created");
    println!("first = {:?}", doubled.next());
    println!("rest = {:?}", doubled.collect::<Vec<_>>());
}