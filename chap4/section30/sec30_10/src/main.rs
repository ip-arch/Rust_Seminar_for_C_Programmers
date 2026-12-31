struct View<'a> {
    text: &'a str,
}

impl<'a> View<'a> {
    fn get(&self) -> &str {
        self.text
    }

    fn get_long(&self) -> &'a str {
        self.text
    }
}

fn main() {
    let message = String::from("Hello");

    let result;

    {
        let view = View { text: &message };
        result = view.get();
    }

    println!("{}", result);
}