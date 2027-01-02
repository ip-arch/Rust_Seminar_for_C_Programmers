fn parse_adc(raw: &str) -> Result<u16, &'static str> {
    match raw.trim().parse::<u16>() {
        Ok(value) => {
            if value > 1023 {
                Err("adc out of range")
            } else {
                Ok(value)
            }
        }
        Err(_) => Err("parse error"),
    }
}

fn main() {
    for input in ["512", "abc", "9999"] {
        match parse_adc(input) {
            Ok(value) => println!("ADC = {}", value),
            Err(error) => println!("Error: {}", error),
        }
    }
}