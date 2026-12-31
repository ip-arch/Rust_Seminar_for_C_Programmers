fn zero_out(region: &mut [u8]) {
    for b in region.iter_mut() {
        *b = 0;
    }
}

fn main() {
    let mut dma_buf = [1u8, 2, 3, 4, 5, 6];

    zero_out(&mut dma_buf[1..4]);

    println!("dma_buf = {:?}", dma_buf);
}