struct SensorConfig {
    channel: u8,
    threshold: u16,
    calibration: [u16; 32],
}

fn show_config(config: &SensorConfig) {
    println!(
        "channel = {}, threshold = {}, calibration = {:?}",
        config.channel,
        config.threshold,
        config.calibration
    );
}

fn main() {
    let config = SensorConfig {
        channel: 0,
        threshold: 400,
        calibration: [0; 32],
    };

    show_config(&config);
}