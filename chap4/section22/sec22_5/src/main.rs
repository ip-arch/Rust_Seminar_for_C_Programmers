use std::fs::File;
use std::io::Read; 

fn main() {
    {
        // ファイルを開く
        let mut file = File::open("sample.txt")
            .expect("ファイルを開けません");

        let mut contents = String::new();
        // ファイル全体を文字列として読み込み
        file.read_to_string(&mut contents).expect("ファイルを読み込めません");

        println!("ファイルを開きました {}", contents);
        // file はこのスコープの中で有効
    } // ここで file の Drop が呼び出され、ファイルが閉じられる

    println!("ファイルを閉じました");
}