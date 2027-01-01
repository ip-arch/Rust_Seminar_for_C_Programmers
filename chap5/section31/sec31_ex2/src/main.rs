mod proto {
    pub enum Command {
        Ping,
        Reset,
    }

    pub(crate) fn reply(cmd: Command) -> &'static str {
        match cmd {
            Command::Ping => "PONG",
            Command::Reset => "OK",
        }
    }
}

mod application {
    use crate::proto::{self, Command};

    pub fn run() {
        println!("{}", proto::reply(Command::Ping));
        println!("{}", proto::reply(Command::Reset));
    }
}

fn main() {
    application::run();
}