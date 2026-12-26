#[derive(Debug)]
struct User {
    name: String,
    nickname: Option<String>,
}

fn main() {
    let u1 = User {
        name: String::from("Shimizu"),
        nickname: None,
    };
    let u2 = User {
        name: String::from("Taro"),
        nickname: Some(String::from("taro-dev")),
    };
    for user in [&u1, &u2] {
        let display = match &user.nickname {
            Some(nickname) => nickname.as_str(),
            None => user.name.as_str(),
        };
        println!("表示名: {}", display);
    }
}