fn main() {
    let names = [1,2,3];
    let count = names.into_iter().count();
    println!("names = {:?}, count = {}", names, count); // OK：配列は Copy なので names は使える
}