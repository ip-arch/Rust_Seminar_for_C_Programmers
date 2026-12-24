fn main() {
    // 1. シャドーイングなら型を変えられる（&str → usize）
    let spaces = "   ";
    println!("spaces:{}:", spaces);
    let ref_spaces = &spaces; // 古い spaces を参照する

    // 同じ名前の新しい変数（数値型）を作る
    let spaces = spaces.len();
    println!("空白の数: {}", spaces);
    println!("ref_spaces:{}:", ref_spaces); // 古い値が読める

    // 2. mut 変数でも、別の型は代入できない
    let mut spaces_mut = "   ";
    // 次の行はエラー（expected `&str`, found `usize`）
    // spaces_mut = spaces_mut.len();
    println!("spaces_mut:{}:", spaces_mut);
}