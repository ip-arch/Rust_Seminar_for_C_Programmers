pub fn checksum(data: &[u8]) -> u8 {
    let mut sum = 0u8;

    for &b in data {
        sum = sum.wrapping_add(b);
    }

    sum
}