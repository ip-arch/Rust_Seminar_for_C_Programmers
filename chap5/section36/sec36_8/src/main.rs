fn call_fn<F: Fn()>(f: &F) {
    f();
}

fn call_fn_mut<F: FnMut()>(f: &mut F) {
    f();
}

fn call_fn_once<F: FnOnce()>(f: F) {
    f();
}

fn main() {
    let text = String::from("Rust");

    // move を付けて String 本体をクロージャ内に移動する（Copy にならない）
    // 中身は読み取るだけなので、Fn・FnMut・FnOnce の3つすべてを実装する
    let mut print_text = move || println!("text = {}", text);

    // 1. Fn として渡せる（不変参照）
    call_fn(&print_text);

    // 2. FnMut としても渡せる（可変参照）
    call_fn_mut(&mut print_text);

    // 3. FnOnce としても渡せる（ここで print_text の所有権が移動する）
    call_fn_once(print_text);

    // 所有権が移動済みのため、次は確実にコンパイルエラーになる
    // call_fn(&print_text); // error[E0382]: borrow of moved value: `print_text`
}
