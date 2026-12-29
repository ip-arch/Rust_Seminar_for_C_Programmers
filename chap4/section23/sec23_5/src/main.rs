fn make_buffer() -> Vec<u8> {
    let mut buf = Vec::new();

    buf.push(0xAA);
    buf.push(0x55);

    buf // 所有権を呼び出し元へ渡す
}

fn main() {
    let data = make_buffer();

    println!("len = {}, data = {:02X?}", data.len(), data);
}