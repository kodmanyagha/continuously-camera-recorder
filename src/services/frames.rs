use super::connection;
use super::droidcam::DroidCam;
use super::local_camera::LocalCamera;
use crate::models::{CameraConfig, CameraKind, VideoSize};
use anyhow::Result;

pub trait FrameSource {
    fn size(&self) -> VideoSize;
    fn next_frame(&mut self) -> Result<Vec<u8>>;
}

pub fn open(camera: &CameraConfig) -> Result<Box<dyn FrameSource>> {
    match camera.kind {
        CameraKind::Usb | CameraKind::Wifi => {
            Ok(Box::new(DroidCam::start(connection::open(camera)?, camera.size)?))
        }
        CameraKind::Local => Ok(Box::new(LocalCamera::start(camera)?)),
    }
}
