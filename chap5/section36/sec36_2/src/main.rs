fn main() {
    let offset = 10;
    // 引数や戻り値の型を省略して定義
    let add_offset = |adc| adc + offset;

    let a = add_offset(512u16); // ここで adc は u16 型と推論される
    let b = add_offset(512u32); // エラー：すでに u16 用に確定しているため u32 は渡せない

    println!("a = {}, b = {}", a, b);
}