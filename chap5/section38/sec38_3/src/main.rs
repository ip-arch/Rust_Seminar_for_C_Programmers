fn sum_first_two(values: &[i32]) -> Option<i32> {
    let first = values.first()?; // None ならここで関数を終了して None を返す
    let second = values.get(1)?;
    Some(first + second)
}

fn main() {
    println!("{:?}", sum_first_two(&[10, 20, 30]));
    println!("{:?}", sum_first_two(&[10]));
}