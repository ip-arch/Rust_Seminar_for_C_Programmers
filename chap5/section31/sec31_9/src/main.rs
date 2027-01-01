mod bus {
    #[derive(Debug)]
    pub enum LinkState {
        Down,
        Up { baud: u32 },
    }
}

fn main() {
    let state = bus::LinkState::Up { baud: 115200 };
    println!("state = {:?}", state);
}