use std::rc::Rc;

fn main() {
    let data = Rc::new(vec![10u8, 20, 30]);

    println!("init = {}", Rc::strong_count(&data));

    {
        let a = Rc::clone(&data);
        let b = Rc::clone(&data);

        println!(
            "in block = {}, len = {}",
            Rc::strong_count(&data),
            a.len() + b.len()
        );
    }

    println!("after block = {}", Rc::strong_count(&data));
}