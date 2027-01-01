mod bus {
    #[derive(Debug)]
    pub enum LinkState {
        Down,
        Up { baud: u32 },
    }

    #[derive(Debug)]
    pub struct UartPort {
        pub id: u8,
        baud: u32,
    }

    impl UartPort {
        pub fn new(id: u8, baud: u32) -> Self {
            Self { id, baud }
        }

        pub fn baud(&self) -> u32 {
            self.baud
        }

        pub fn state(&self) -> LinkState {
            LinkState::Up {
                baud: self.baud,
            }
        }
    }
}

fn main() {
    let port = bus::UartPort::new(1, 115200);
    let state = port.state();

    println!("id={}, baud = {}, state={:?}", port.id, port.baud(), state);
}