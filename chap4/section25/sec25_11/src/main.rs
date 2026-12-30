fn main() {
    let value = 10;
    let r = &value;

    *r = 20; // コンパイルエラー
}