pub struct Counter {
    value: u32,
}

impl Counter {
    pub fn new(start: u32) -> Self {
        Self { value: start }
    }

    pub fn inc(&mut self) {
        self.value += 1;
    }

    pub fn value(&self) -> u32 {
        self.value
    }
}

