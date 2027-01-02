fn parse_u16(raw: &str) -> Result<u16, &'static str> {
    let trimmed = raw.trim();

    let val = trimmed
        .parse::<u16>()
        .map_err(|_| "parse error")?;

    if val > 1023 {
        return Err("adc out of range");
    }

    Ok(val)
}

fn read_scaled(raw: &str) -> Result<u32, &'static str> {
    let adc = parse_u16(raw)?;

    Ok(u32::from(adc) * 5000 / 1023)
}

fn main() -> Result<(), &'static str> {
    println!("mv = {}", read_scaled(" 512 ")?);
    println!("err = {:?}", read_scaled("9999"));
    println!("mv = {}", read_scaled(" a384 ")?);

    Ok(())
}