fn main() {
    let mut devices = vec![
        String::from("GPIO"),
        String::from("UART"),
        String::from("SPI"),
    ];

    let last = devices.remove(0);

    println!("取り出した要素: {:?}", last);
    println!("残った要素: {:?}", devices);
}