fn double(x: i32) -> i32 {
   x * 2
}

fn main() {
    for raw in ["25", "bad"] {
        let doubled = raw
            .parse::<i32>()
            .map(double)
            .unwrap_or(0);

        println!("{} -> {}", raw, doubled);
    }
}