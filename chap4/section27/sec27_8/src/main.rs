fn main() {
    let mut log = String::from("start");

    // 不変借用
    let r_imm = &log;
    println!("len = {}", r_imm.len());

    // r_imm の最後の利用が終了

    // 可変借用
    let r_mut = &mut log;
    r_mut.push_str(": ok");

    // r_mut の最後の利用が終了

    println!("log = {}", log);
}