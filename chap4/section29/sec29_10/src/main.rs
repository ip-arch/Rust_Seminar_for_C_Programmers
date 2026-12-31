fn head(slice: &[u8]) -> Option<&u8> {
    slice.first()
}

fn main() {
    let series: [u8; 5] = [1, 2, 3, 4, 5];
    let h = head(&series);
    println!("head(series) = {:?}", h);
}
