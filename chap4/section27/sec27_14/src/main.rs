fn main() {
    let mut v = vec![10, 20, 30];

    let first = v[0];

    v.push(40);

    println!("{}", first);
    println!("{:?}", v);
}