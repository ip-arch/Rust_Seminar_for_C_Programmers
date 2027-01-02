fn make_adder(step: i32) -> impl Fn(&mut i32) -> i32 {
    move |value| {
        *value += step;
        *value
    }
}

fn main() {
    let add_seven = make_adder(7);
    let mut value = 10;
    let result = add_seven(&mut value);
    println!("result = {}, value = {}", result, value);

}