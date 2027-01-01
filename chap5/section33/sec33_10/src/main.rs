#[derive(Debug)]
struct FixedBuffer<T, const N: usize> {
    buf: [T; N],
    len: usize,
}

impl<T: Copy + Default, const N: usize> FixedBuffer<T, N> {
    fn new() -> Self {
        Self { buf: [T::default(); N], len: 0 }
    }

    fn push(&mut self, item: T) -> bool {
        if self.len == N {
            return false;
        }
        self.buf[self.len] = item;
        self.len += 1;
        true
    }

    fn as_slice(&self) -> &[T] {
        &self.buf[..self.len]
    }
}

fn main() {
    let mut buffer: FixedBuffer<u8, 4> = FixedBuffer::new();
    println!("{}", buffer.push(0xAA));
    println!("{}", buffer.push(0x55));
    println!("{:?}", buffer.as_slice());
}
