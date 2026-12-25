fn main() {
    let x = 10;
    let y;
    {
        y = 20;
        println!("x = {}, y = {}", x, y);
    }
    println!("x = {}, y = {}", x, y);
}