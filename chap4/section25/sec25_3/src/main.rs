fn main() {
    let temp_c: i16 = 25;
    let p: &i16 = &temp_c;

    println!("*p = {}", *p);
    println!("temp_c = {}", temp_c);
}