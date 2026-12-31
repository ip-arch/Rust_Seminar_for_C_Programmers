fn wrong<'a, 'b>(a: &'a str, b: &'b str) -> &'a str {
    b // 'b の参照を 'a として返すことはできない
}
fn main() {}