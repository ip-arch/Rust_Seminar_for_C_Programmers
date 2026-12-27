#[derive(Debug)]
enum ParseScoreError {
    Empty,
    InvalidNumber,
    OutOfRange,
}

fn parse_score(input: &str) -> Result<u32, ParseScoreError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseScoreError::Empty);
    }
    let score = match trimmed.parse::<u32>() {
        Ok(n) => n,
        Err(_) => return Err(ParseScoreError::InvalidNumber),
    };
    if score > 100 {
        return Err(ParseScoreError::OutOfRange);
    }
    Ok(score)
}

fn main() {
    for raw in ["85", "", "abc", "120"] {
        match parse_score(raw) {
            Ok(s) => println!("{:?} -> {}点", raw, s),
            Err(e) => println!("{:?} -> エラー: {:?}", raw, e),
        }
    }
}