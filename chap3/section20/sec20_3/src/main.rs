fn main() {
    let mut stack = Vec::new();

    stack.push("first");
    stack.push("second");

    println!("{:?}", stack.pop());
    println!("{:?}", stack.pop());
    println!("{:?}", stack.pop());
}