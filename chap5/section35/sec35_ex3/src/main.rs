use std::sync::Arc;
use std::thread;

fn main() {
    let samples = Arc::new(vec![100u16, 200, 300]);

    let mut threads = Vec::new();

    for idx in 0..3 {
        let s = Arc::clone(&samples);

        threads.push(thread::spawn(move || {
            println!("t{}: first={}", idx, s[0]);
        }));
    }

    for t in threads {
        t.join().unwrap();
    }

    println!(
        "final strong_count = {}",
        Arc::strong_count(&samples)
    );
}