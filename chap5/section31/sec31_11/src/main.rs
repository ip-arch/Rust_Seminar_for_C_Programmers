mod device {
    pub mod gpio {
        pub fn init() {
            println!("GPIO initialized");
        }
    }

    pub mod uart {
        pub fn init() {
            println!("UART initialized");
        }

        pub fn setup() {
            super::gpio::init();
        }
    }
}

fn main() {
    device::uart::init();
    device::uart::setup();
}