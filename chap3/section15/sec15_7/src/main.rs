fn main() {
    let x = 10;
    {
        let x = 20;
        println!("inner x = {}", x);
    }
    println!("outer x = {}", x);
}