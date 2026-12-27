fn main() {
    let values = [Ok(10),  Err("abc")];
    for value in &values {
        println!("value = {:?}", value);
        println!("Result to Option:  is_ok(): {:?}, is_err(): {:?}, .ok():  {:?}", value.is_ok(), value.is_err(), value.ok());
        let opt = value.ok();
        println!("Option to Result: ok_or(): {:?}", opt.ok_or("エラー"));
    }
}
