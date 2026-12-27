fn main() {
    let lines = ["A,100", "B,bad", "C,250", "D,300", "E400"];
    let mut prices = Vec::new();

    for line in lines {
        let mut parts = line.split(',');
        let _name = parts.next();

        if let Some(price_str) = parts.next() {
            match price_str.trim().parse::<u32>() {
                Ok(price) => prices.push(price),
                Err(_) => println!("価格を変換できません: {}", line),
            }
        }
        else {
            println!("形式が不正です:{}", line);
        }
    }
    let total: u32 = prices.iter().sum();

    println!("prices = {:?}", prices);
    println!("total = {}", total);
}