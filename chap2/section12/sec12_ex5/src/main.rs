fn main() {
    'outer: for i in 1..=5 {
        for j in 1..=5 {
            if i + j == 6 {
                break 'outer;
            }
            println!("({}, {})", i, j);
        }
    }
}