fn main() {
    let a = 'A';
    let b = "A";
    let c = 'あ';
    let d = "あ";

    println!("{}", std::mem::size_of_val(&a));
    println!("{}", b.len());
    println!("{}", std::mem::size_of_val(&c));
    println!("{} {}", d.len(), d.chars().count());
}