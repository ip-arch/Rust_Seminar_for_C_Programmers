fn run_once<F>(f: F)
where
    F: FnOnce(),
{
    f();
}

fn main() {
    let message = String::from("finished");

    run_once(move || {
        println!("{}", message);
    });
}