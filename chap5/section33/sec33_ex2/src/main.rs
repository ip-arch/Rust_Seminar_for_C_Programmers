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
        if self.len == N { return false; }
        self.buf[self.len] = item;
        self.len += 1;
        true
    }

    fn len(&self) -> usize { self.len }
    fn is_full(&self) -> bool { self.len == N }
    fn as_slice(&self) -> &[T] { &self.buf[..self.len] } 
}

fn main() {
    let mut adc: FixedBuffer<u16, 3> = FixedBuffer::new();
    let a = adc.push(512);
    let b = adc.push(768);
    let c = adc.push(1023);
    let d = adc.push(400);
    println!("ok=({}, {}, {}, {})", a, b, c, d);
    println!("len={}, full={}, buf={:?}", adc.len(), adc.is_full(), adc.as_slice());
}