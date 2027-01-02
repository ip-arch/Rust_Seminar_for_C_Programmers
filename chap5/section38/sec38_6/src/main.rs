use std::fmt;

#[allow(dead_code)]
#[derive(Debug, PartialEq)]
enum SensorError {
    ParseFailed,
    OutOfRange(u16),
    BusTimeout,
}

impl fmt::Display for SensorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SensorError::ParseFailed => {
                write!(f, "failed to parse sensor value")
            }
            SensorError::OutOfRange(v) => {
                write!(f, "sensor value out of range: {}", v)
            }
            SensorError::BusTimeout => {
                write!(f, "bus communication timeout")
            }
        }
    }
}

impl std::error::Error for SensorError {}

fn read_adc(raw: &str) -> Result<u16, SensorError> {
    let v = raw.trim()
        .parse::<u16>()
        .map_err(|_| SensorError::ParseFailed)?;

    if v > 1023 {
        return Err(SensorError::OutOfRange(v));
    }

    Ok(v)
}

fn main() {
    for input in ["640", "abc", "2000"] {
        match read_adc(input) {
            Ok(v) => println!("{} -> Ok({})", input, v),
            Err(e) => println!("{} -> Err({:?}: {})", input, e, e),
        }
    }
}