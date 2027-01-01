mod device {
    pub mod gpio {
        pub fn init() {
            println!("GPIO initialized");
        }
    }
}

fn main() {
    device::gpio::init();
    device::gpio::init();
}