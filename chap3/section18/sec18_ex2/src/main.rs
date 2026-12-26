fn find_index(data: &[i32], value: i32) -> Option<usize> {
    for i in 0..data.len() {
        if data[i] == value {
            return Some(i);
        }
    }
    None
}

fn main() {
    let data =  [10, 20, 30, 40];

    for target in [30, 50] {
        match find_index(&data, target) {
            Some(index) => println!("{} はインデックス {} に見つかりました", target, index),
            None => println!("{} は見つかりませんでした", target),
        }
    }
}