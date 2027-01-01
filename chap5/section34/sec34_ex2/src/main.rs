fn max_slice<T>(items: &[T]) -> Option<T>
where
    T: PartialOrd + Copy,
{
    let mut iter = items.iter();
    let Some(&first) = iter.next() else {
        return None;
    };
    let mut best = first;

    for &item in iter {
        if item > best {
            best = item;
        }
    }

    Some(best)
}

fn main() {
    let samples = [120u16, 980, 512, 1023];
    let empty: [u16; 0] = [];

    println!("max = {:?}", max_slice(&samples));
    println!("empty = {:?}", max_slice(&empty));
}