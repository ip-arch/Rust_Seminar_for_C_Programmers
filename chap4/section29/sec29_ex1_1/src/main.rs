fn main() {
    let r: &String;
    {
        let s = String::from("Rust");
        r = &s;
        println!("{}", r);
    }
}