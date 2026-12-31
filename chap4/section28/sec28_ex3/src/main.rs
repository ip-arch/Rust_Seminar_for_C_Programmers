fn reverse_slice(values: &mut [i32]) {
    let n = values.len();

    for i in 0..(n / 2) {
        values.swap(i, n - 1 - i);
    }
}

fn main() {
    let mut values = vec![1, 2, 3, 4, 5, 6, 7];

    reverse_slice(&mut values[1..6]);

    println!("values = {:?}", values);
}
