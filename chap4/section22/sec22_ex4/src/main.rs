use std::fs::{self, File};
use std::io::Write;

fn main() {
    {
        // ファイルを作成する
        let mut file = File::create("sample.txt")
            .expect("ファイルを作成できません");

        // ファイルに文字列を書き込む
        file.write_all("Rustの所有権を学習しています。".as_bytes())
            .expect("ファイルに書き込めません");

        println!("ファイルに書き込みました");
    } // ここで file の Drop が呼び出され、ファイルが閉じられる

    // ファイルを読み込む
    let contents = fs::read_to_string("sample.txt")
        .expect("ファイルを読み込めません");

    println!("ファイルの内容: {}", contents);
}