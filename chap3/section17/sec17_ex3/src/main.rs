enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Say(String),
}

fn main() {
    let commands = [
        Command::Move { x: 10, y: -5 },
        Command::Say(String::from("hello")),
        Command::Quit,
    ];
    for cmd in &commands {
        if let Command::Move { x, y } = cmd {
            println!("移動: ({}, {})", x, y);
        }
    }
}