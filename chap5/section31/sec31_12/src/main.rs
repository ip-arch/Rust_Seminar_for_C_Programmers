mod device {
    pub mod gpio {
        pub fn init() {
            println!("GPIO initialized");
        }
    }
}

mod app {
    pub fn start() {
        crate::device::gpio::init();
    }
}

fn main() {
    app::start();
}