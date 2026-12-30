fn main() {
    let s = String::from("ok");

    let r1 = &s;
    let r2 = r1;

    println!("r1 = {:p}", r1);
    println!("r2 = {:p}", r2);
    println!("&s = {:p}", &s);
    println!("s = {:p}", s.as_ptr());
}