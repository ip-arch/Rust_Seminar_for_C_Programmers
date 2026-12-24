use std::hint::black_box;

fn main() {
    // 1. 値が溢れる（上位ビットが消える）のはOKな例: u8 (8bit) で 0b1000_0000 << 1
    let a: u8 = black_box(0b1000_0000);
    let shift_ok: u32 = black_box(1);
    let overflow_value = a << shift_ok;
    println!(
        "[OK: 値あふれ] 0b{:08b} << {} = 0b{:08b} ({})",
        a, shift_ok, overflow_value, overflow_value
    );

    // 2. シフト量が型のビット幅(8)以上の例: u8 で shift = 8 (または 9)
    //    - debug: attempt to shift left with overflow でパニック
    //    - release: 8 % 8 == 0 として扱われ、元の値のまま返ることがある
    let b: u8 = black_box(0b0000_0011);
    let shift_too_large: u32 = black_box(8);
    println!(
        "[NG: シフト量過大] 0b{:08b} << {} を実行します...",
        b, shift_too_large
    );

    let result = b << shift_too_large;
    println!(
        "[releaseで返却] 0b{:08b} << {} = 0b{:08b} ({})",
        b, shift_too_large, result, result
    );
}