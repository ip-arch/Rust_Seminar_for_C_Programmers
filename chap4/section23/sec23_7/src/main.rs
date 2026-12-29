struct Sensor {
    name: String,
    code: u8,
}

fn main() {
    let s1 = Sensor {
        name: String::from("TMP102"),
        code: 0x48,
    };

    let s2 = s1; // 構造体全体をムーブ

    println!("{}: 0x{:02X}", s2.name, s2.code);

    // println!("{}", s1.name); // コンパイルエラー
}