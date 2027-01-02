use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum AppError {
    Parse(ParseIntError),
    OutOfRange(u16),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Parse(e) => write!(f, "parse error: {}", e),
            AppError::OutOfRange(v) => write!(f, "out of range: {}", v),
        }
    }
}

impl std::error::Error for AppError {}

// ParseIntError から AppError への変換ルールを定義
impl From<ParseIntError> for AppError {
    fn from(error: ParseIntError) -> Self {
        AppError::Parse(error)
    }
}

fn read_adc(raw: &str) -> Result<u16, AppError> {
    // ParseIntError が発生すると、From 実装により自動的に AppError::Parse に変換される
    let value = raw.trim().parse::<u16>()?;

    if value > 1023 {
        return Err(AppError::OutOfRange(value));
    }

    Ok(value)
}

fn main() {
    for input in ["512", "abc", "2000"] {
        match read_adc(input) {
            Ok(value) => println!("Ok({})", value),
            Err(AppError::Parse(error)) => {
                println!("Parse error: {}", error);
            }
            Err(AppError::OutOfRange(value)) => {
                println!("Out of range: {}", value);
            }
        }
    }
}