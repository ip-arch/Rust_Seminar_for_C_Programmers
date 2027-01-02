#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UartError {
    Timeout,
    FramingError,
    Overrun,
}

fn receive_byte(status: u8) -> Result<u8, UartError> {
    match status {
        0 => Ok(0x55),
        1 => Err(UartError::Timeout),
        2 => Err(UartError::FramingError),
        _ => Err(UartError::Overrun),
    }
}

fn main() {
    for status in 0..4 {
        println!("{:?}", receive_byte(status));
    }
}