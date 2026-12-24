fn main() {
    let crab: char = '🦀'; // char はUnicodeスカラー値1つ
    println!("crab = {}", crab);

    // 次の行はエラー（7個の char は1つの char に入らない）
    // let family: char = '👨‍👩‍👧‍👦';
    let family = "👨‍👩‍👧‍👦"; // 文字列（&str）なら入る
    println!("family = {}", family);
    println!("バイト数: {}", family.len());
    println!("charの数: {}", family.chars().count());

    for c in family.chars() {
        println!("U+{:04X} {}", c as u32, c);
    }
}