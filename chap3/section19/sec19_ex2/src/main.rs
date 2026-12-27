#[derive(Debug)]
enum ScoreError {
    Empty,
    InvalidFormat,
    OutOfRange,
}

fn parse_score(s: &str) -> Result<u32, ScoreError> {
    let t = s.trim();
    if t.is_empty() {
        return Err(ScoreError::Empty);
    }
    let n = match t.parse::<u32>() {
        Ok(n) => n,
        Err(_) => return Err(ScoreError::InvalidFormat),
    };
    if n < 1 || n > 100 {
        return Err(ScoreError::OutOfRange);
    }
    Ok(n)
}

fn main() {
    for s in ["50", "  ", "xyz", "0", "101"] {
        println!("{:?} => {:?}", s, parse_score(s));
    }
}