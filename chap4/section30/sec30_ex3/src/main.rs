struct LineReader<'a> {
    line: &'a str,
}

impl<'a> LineReader<'a> {
    fn starts_with_prefix(&self, prefix: &str) -> bool {
        self.line.starts_with(prefix)
    }

    fn contains_error(&self) -> bool {
        self.line.contains("ERROR")
    }
}

fn main() {
    let lines = [
        "UART:OK",
        "SPI:ERROR",
        "I2C:OK",
    ];

    for line in &lines {
        let reader = LineReader { line };

        println!(
            "{}: prefix={}, error={}",
            line,
            reader.starts_with_prefix("UART:"),
            reader.contains_error()
        );
    }
}