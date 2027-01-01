mod device {
    pub mod gpio {
        fn init() {
            println!("GPIO initialized");
        }
    }
}

fn main() {
    device::gpio::init();
}