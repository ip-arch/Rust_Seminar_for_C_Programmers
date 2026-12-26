#[derive(Debug)]
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Say(String),
}

fn main() {
    let commands = [
        Command::Move { x: 0, y: -5 },
        Command::Say(String::from("ready")),
        Command::Quit,
    ];

    for cmd in &commands {
        match cmd {
            Command::Quit => {
                println!("終了");
            }
            Command::Move { x : 0, y : 0 } => {
                println!("移動: 原点");
            }
            Command::Move { x, y } => {
                println!("移動: ({}, {})", x, y);
            }
            Command::Say(message) => {
                println!("発話: {}", message);
            }
        }
    }
}