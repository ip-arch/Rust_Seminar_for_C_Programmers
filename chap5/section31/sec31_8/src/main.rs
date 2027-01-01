mod bus {
    #[derive(Debug)]
    pub struct UartPort {
        pub id: u8,
        baud: u32,
    }

    impl UartPort {
        pub fn new(id: u8, baud: u32) -> Self {
            Self { id, baud }
        }

        pub fn get_baud(&self) -> u32 {
            self.baud
        }
    }
}

fn main() {
    let port = bus::UartPort::new(1, 115200);

    println!("id = {}", port.id);
    println!("baud = {}", port.get_baud());
}
