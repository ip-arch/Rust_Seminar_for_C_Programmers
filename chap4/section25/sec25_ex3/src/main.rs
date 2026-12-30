fn max_ref(values: &[i32]) -> Option<&i32> {
    let mut iter = values.iter();

    let Some(mut best) = iter.next() else {
        return None;
    };

    for value in iter {
        if value > best {
            best = value;
        }
    }

    Some(best)
}

fn main() {
    let nums = [12, 45, 7, 33];
    let empty: [i32; 0] = [];

    println!("max(nums) = {:?}", max_ref(&nums));
    println!("max(empty) = {:?}", max_ref(&empty));
}