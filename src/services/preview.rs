use anyhow::Result;
use gpui_kit::RenderImage;
use image::{Frame, ImageFormat, RgbaImage};
use std::sync::Arc;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::thread;

pub struct Preview {
    frames: SyncSender<Vec<u8>>,
}

impl Preview {
    pub fn start(show: impl Fn(Arc<RenderImage>) + Send + 'static) -> Self {
        let (frames, waiting) = sync_channel::<Vec<u8>>(1);
        thread::spawn(move || {
            for frame in waiting {
                if let Ok(picture) = decode(&frame) {
                    show(picture);
                }
            }
        });
        Self { frames }
    }

    pub fn send(&self, frame: Vec<u8>) {
        let _ = self.frames.try_send(frame);
    }
}

fn change_rgba_to_bgra(picture: &mut RgbaImage) {
    for pixel in picture.pixels_mut() {
        pixel.0.swap(0, 2);
    }
}

fn decode(jpeg: &[u8]) -> Result<Arc<RenderImage>> {
    let mut picture = image::load_from_memory_with_format(jpeg, ImageFormat::Jpeg)?.into_rgba8();
    change_rgba_to_bgra(&mut picture);
    Ok(Arc::new(RenderImage::new(vec![Frame::new(picture)])))
}
