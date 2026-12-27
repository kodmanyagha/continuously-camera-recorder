use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraConfig {
    pub id: String,
    pub name: String,
    pub kind: CameraKind,
    pub device: PathBuf,
    pub device_name: String,
    pub phone_ip: String,
    pub port: u16,
    pub fps: u32,
    pub minutes: u64,
    pub size: VideoSize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CameraKind {
    #[default]
    Usb,
    Wifi,
    Local,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoSize {
    pub width: u32,
    pub height: u32,
}

impl VideoSize {
    pub const CHOICES: [VideoSize; 3] = [
        VideoSize { width: 640, height: 480 },
        VideoSize { width: 1280, height: 720 },
        VideoSize { width: 1920, height: 1080 },
    ];
}

impl fmt::Display for VideoSize {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}x{}", self.width, self.height)
    }
}

impl CameraConfig {
    pub const FPS_CHOICES: [u32; 4] = [15, 24, 30, 60];

    pub fn same_device(&self, other: &CameraConfig) -> bool {
        self.kind == other.kind
            && match self.kind {
                CameraKind::Usb => self.port == other.port,
                CameraKind::Wifi => self.phone_ip == other.phone_ip && self.port == other.port,
                CameraKind::Local => self.device == other.device,
            }
    }

    pub fn file_name(&self) -> String {
        self.name.chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect()
    }
}

impl Default for CameraConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            kind: CameraKind::Usb,
            device: PathBuf::new(),
            device_name: String::new(),
            phone_ip: String::new(),
            port: 4747,
            fps: 30,
            minutes: 15,
            size: VideoSize { width: 1280, height: 720 },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_device_looks_only_at_the_device() {
        let wifi = |ip: &str, fps| CameraConfig {
            kind: CameraKind::Wifi,
            phone_ip: ip.into(),
            fps,
            ..Default::default()
        };
        assert!(wifi("10.0.0.1", 15).same_device(&wifi("10.0.0.1", 30)));
        assert!(!wifi("10.0.0.1", 15).same_device(&wifi("10.0.0.2", 15)));
        assert!(!wifi("10.0.0.1", 15).same_device(&CameraConfig::default()));
    }

    #[test]
    fn file_name_has_no_special_letters() {
        let camera = CameraConfig { name: "Ön kapı/1".into(), ..Default::default() };
        assert_eq!(camera.file_name(), "Ön-kapı-1");
    }
}
