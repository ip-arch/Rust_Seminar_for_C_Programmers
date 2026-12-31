fn clamp_all(values: &mut [i32], max_val: i32) {
    for v in values.iter_mut() {
        if *v > max_val {
            *v = max_val;
        }
    }
}

fn main() {
    let mut adc = [120, 980, 1050, 512];

    clamp_all(&mut adc, 1023);

    println!("adc = {:?}", adc);
}