fn main() {
    let cmd = 2;
    let x = {1;2; 3};
    println!("x = {}", x);
    let action = match cmd {
        1 => "新規作成",
        2 | 3 => "編集または閲覧",
        4..=9 => "その他の番号",
        _ => "不明なコマンド",
    };
    println!("action = {}", action);
}