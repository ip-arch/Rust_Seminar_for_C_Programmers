fn append_tag(mut s: String) -> String {
    s.push_str(" [ok]");
    s
}

fn main() {
    let s = String::from("log");

    let s = append_tag(s); // 戻り値を受け取る

    println!("{}", s);
}