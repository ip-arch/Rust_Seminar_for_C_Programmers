use std::fmt;

#[allow(dead_code)]
#[derive(Debug)]
enum SensorError {
    ParseFailed,
    OutOfRange(u16),
    BusTimeout,
    ChecksumMismatch,
}

impl fmt::Display for SensorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SensorError::ParseFailed => {
                write!(f, "failed to parse sensor value")
            }
            SensorError::ChecksumMismatch => {
                write!(f, "checksum mismatch")
            }
            SensorError::BusTimeout => {
                write!(f, "bus communication timeout")
            }
            SensorError::OutOfRange(v) => {
                write!(f, "sensor value out of range: {}", v)
            }
        }
    }
}

impl std::error::Error for SensorError {}

fn check_frame(ok_sum: bool) -> Result<(), SensorError> {
    if !ok_sum {
        return Err(SensorError::ChecksumMismatch);
    }

    Ok(())
}

fn main() {
    match check_frame(false) {
        Ok(()) => println!("Frame OK"),
        Err(e @ SensorError::ChecksumMismatch) => println!("Checksum error: {}", e),
        Err(error) => println!("Error: {}", error),
    }
}