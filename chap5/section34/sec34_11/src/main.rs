struct Millivolt(u16);

impl std::fmt::Display for Millivolt {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        write!(f, "{} mV", self.0)
    }
}

fn main() {
    let voltage = Millivolt(3300);

    println!("voltage = {}", voltage);
}