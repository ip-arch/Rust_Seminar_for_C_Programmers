struct Color(u8, u8, u8);
fn main() {
    let c1 = Color(255, 255, 255);
    let c2 = (255, 255, 255);
    // c1とc2は異なる型なので、そのまま代入できない
    let c3 : Color = c2;
}