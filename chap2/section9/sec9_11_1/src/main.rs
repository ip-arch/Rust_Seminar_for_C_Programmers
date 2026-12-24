fn main() {
    let s = String::from("こんにちは");
   println!("s.get() : {:?} s.is_char_boundary(2) : {}", s.get(0..2), s.is_char_boundary(2));
   println!("s.get() : {:?} s.is_char_boundary(3) : {}", s.get(0..3), s.is_char_boundary(3));
}
