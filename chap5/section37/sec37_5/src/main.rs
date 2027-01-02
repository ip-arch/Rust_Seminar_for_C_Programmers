fn main() {
    let data = [10, 20, 30];
    let total: i32 = data.iter().sum();
    println!("total = {}", total);
    println!("data = {:?}", data);
}