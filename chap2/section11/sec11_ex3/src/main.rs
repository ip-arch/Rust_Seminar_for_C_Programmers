fn main() {
    let code: i32 = 200;
    let label = match code {
        200 => "OK",
        404 => "Not Found",
        500 | 502 | 503 => "Server Error",
        _ => "Other Status",
    };
    println!("{}", label);
}