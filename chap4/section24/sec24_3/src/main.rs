fn main() {
    let v1 = vec![10, 20, 30];
    let mut v2 = v1.clone();

    v2.push(40);

    println!("v1 = {:?}", v1);
    println!("v2 = {:?}", v2);
}