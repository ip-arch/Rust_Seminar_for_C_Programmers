use std::thread;

fn main() {
    let tag = String::from("worker");

    let handle = thread::spawn(move || {
        println!("thread: {}", tag);
    });

    handle.join().unwrap();
}