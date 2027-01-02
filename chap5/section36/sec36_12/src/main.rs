struct EventHandler {
    // クロージャをヒープに確保して保持する（'static ライフタイムが必要）
    callback: Option<Box<dyn Fn()>>,
}

impl EventHandler {
    fn new() -> Self {
        Self { callback: None }
    }

    fn set_callback<F>(&mut self, f: F)
    where
        F: Fn() + 'static,
    {
        self.callback = Some(Box::new(f));
    }

    fn trigger(&self) {
        if let Some(cb) = &self.callback {
            cb();
        }
    }
}

// コールバックを登録する関数（この関数が終わるとローカル変数 device_name は破棄される）
fn register_callback(handler: &mut EventHandler) {
    let device_name = String::from("Sensor-A");

    // move を付けないと、関数終了時に破棄される device_name を借用しようとしてコンパイルエラーになる
    handler.set_callback(move || {
        println!("[Event] {} triggered", device_name);
    });
}

fn main() {
    let mut handler = EventHandler::new();

    // 別の関数内でコールバックを登録する
    register_callback(&mut handler);

    // register_callback が終了してローカル変数が消えた後でも安全に呼び出せる
    handler.trigger();
}
