mod inner {
    pub fn version() -> &'static str {
        "1.0"
    }
}

mod api {
    pub use super::inner::version;
}

fn main() {
    println!("ver = {}", api::version());
}