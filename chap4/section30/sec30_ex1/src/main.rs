fn pick<'a>(cond: bool, x: &'a str, y: &'a str) -> &'a str {
    if cond {
        x
    } else {
        y
    }
}

fn main() {
    let primary = "UART";
    let secondary = "SPI";

    println!("selected = {}", pick(true, primary, secondary));
    println!("selected = {}", pick(false, primary, secondary));
}