fn length_and_return(s: String) -> (String, usize) {
    let len = s.len();
    (s, len)
}
// let (s, len) = length_and_return(s);

fn main() {
    let msg = String::from("ready");

    let msg = length_and_return(msg);

    println!("{:?}", msg);
}