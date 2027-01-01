mod protocol;
mod driver;

fn main() {
    let frm = protocol::frame();
    println!("frame = {:02X?}", frm);

    driver::gpio::init();
}