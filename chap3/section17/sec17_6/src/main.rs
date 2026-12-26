#[derive(Debug)]
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Say(String),
}

fn main() {
    let cmd = Command::Move { x: 10, y: -5 };
    if let Command::Move { x, y } = cmd {
        println!("移動: ({}, {})", x, y);
    }
}