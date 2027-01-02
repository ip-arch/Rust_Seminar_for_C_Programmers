fn make_adder(step: i32) -> impl Fn(i32) -> i32 {
    move |x| x + step
}

fn main() {
    let add_five = make_adder(5);
    println!("{}", add_five(10));
    println!("{}", add_five(20));
}