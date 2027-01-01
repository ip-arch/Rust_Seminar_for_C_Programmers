use std::sync::Arc;
use std::thread;

fn main() {
    let shared_id = Arc::new(String::from("NODE-01"));

    let mut handles = Vec::new();

    for i in 0..10 {
        let id = Arc::clone(&shared_id);

        handles.push(thread::spawn(move || {
            println!("worker {} -> {}", i, id);
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!(
        "final strong_count = {}",
        Arc::strong_count(&shared_id)
    );
}