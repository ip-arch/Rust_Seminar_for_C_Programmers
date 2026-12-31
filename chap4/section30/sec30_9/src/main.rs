#[derive(Debug)]
struct FrameView<'a> {
    header: &'a [u8],
    payload: &'a [u8],
}

impl<'a> FrameView<'a> {
    fn from_frame(frame: &'a [u8]) -> Option<Self> {
        if frame.len() < 2 {
            return None;
        }

        Some(Self {
            header: &frame[..2],
            payload: &frame[2..],
        })
    }

    fn payload_len(&self) -> usize {
        self.payload.len()
    }
}

fn main() {
    let rx = [0xAA, 0x55, 0x01, 0x02, 0x03];

    if let Some(view) = FrameView::from_frame(&rx) {
        println!(
            "payload_len = {}, header = {:?}, view = {:?}",
            view.payload_len(),
            view.header,
            view
        );
    }
}