#[derive(Debug)]
struct Resource {
    id: u32,
}

impl Drop for Resource {
    fn drop(&mut self) {
        println!("Resource {} を破棄", self.id);
    }
}

fn main() {
    {
        let d1 = Resource {
            id: 1,
        };
        println!("d1 = {:?}", d1);
    }
    let d2 = Resource {
        id: 2,
    };
    println!("d2 = {:?}", d2);
}