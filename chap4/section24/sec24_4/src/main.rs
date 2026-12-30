fn main() {
    let v1 = vec![
        String::from("GPIO"),
        String::from("UART"),
    ];

    let mut v2 = v1.clone();

    v2[0].push_str("-SIM");

    println!("v1 = {:?}", v1);
    println!("v2 = {:?}", v2);
}