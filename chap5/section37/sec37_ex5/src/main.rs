fn main() {
    let data = [1, 2, 3, 4];
    let it = data.iter().map(|x| {
        println!("processing {}", x);
        x * 2
    });
    println!("created");
    let result: Vec<_> = it.take(2).collect();
    println!("result = {:?}", result);
}