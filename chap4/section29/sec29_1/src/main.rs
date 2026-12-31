fn main() {
    let r: &i32;
    {
        let x = 42;
        r = &x;
    }
    println!("{}", r);
}