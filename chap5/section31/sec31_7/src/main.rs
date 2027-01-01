mod device {
    mod internal {
        pub(super) fn reset() {
            println!("device reset");
        }
    }

    pub fn initialize() {
        internal::reset();
    }
}

fn main() {
    device::initialize();
}