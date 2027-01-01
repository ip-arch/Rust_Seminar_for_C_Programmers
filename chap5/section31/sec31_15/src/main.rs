mod device {
    pub mod gpio {
        pub fn init() {
            println!("GPIO initialized");
        }
    }
}

use device::gpio::init;

fn main() {
    init();
    init();
}