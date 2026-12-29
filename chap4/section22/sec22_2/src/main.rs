struct Resource {
    name: String,
}

impl Drop for Resource {
    fn drop(&mut self) {
        println!("drop: {}", self.name);
    }
}

fn main() {
    let _r1 = Resource { name: String::from("outer") };

    {
        let _r2 = Resource { name: String::from("inner") };
        println!("inner block");
    }

    println!("outer block");
    let _a = Resource { name: String::from("a") };
    let _b = Resource { name: String::from("b") };
    println!("end of main");
}