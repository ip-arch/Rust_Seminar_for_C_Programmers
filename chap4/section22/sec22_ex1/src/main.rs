fn main() {
    let s1 = String::from("outer");

    {
        let s2 = String::from("inner");
        println!("{} / {}", s1, s2);
    }

    println!("{}", s1);
}