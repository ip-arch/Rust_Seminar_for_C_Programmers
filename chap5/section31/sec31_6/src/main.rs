mod internal {
    pub(crate) fn log_message(message: &str) {
        println!("[LOG] {}", message);
    }
}

fn main() {
    internal::log_message("starting");
}