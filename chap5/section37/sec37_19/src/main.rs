fn main() {
    let names = vec![String::from("A"), String::from("B")];
    let count = names.into_iter().count();
   println!("{:?}, count = {}", names, count); // エラー：names の所有権は移動済み
}
