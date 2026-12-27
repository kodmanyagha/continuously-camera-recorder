use crate::language::t;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};

const GIVES_VIDEO: u32 = 0x1;
const DEVICE_INFO_REQUEST: u64 = 0x8068_5600;

#[derive(Debug, Clone, PartialEq)]
pub struct FoundCamera {
    pub name: String,
    pub path: PathBuf,
}

#[repr(C)]
#[derive(Default)]
struct DeviceInfo {
    driver: [u8; 16],
    card: [u8; 32],
    bus: [u8; 32],
    version: u32,
    all_features: u32,
    features: u32,
    reserved: [u32; 3],
}

pub fn list() -> Vec<FoundCamera> {
    let mut devices: Vec<(u32, PathBuf)> =
        files_in("/dev").into_iter().filter_map(|path| Some((video_number(&path)?, path))).collect();
    devices.sort();
    devices.into_iter().filter_map(|(number, path)| read_camera(number, &path)).collect()
}

fn read_camera(number: u32, path: &Path) -> Option<FoundCamera> {
    let info = read_device_info(path)?;
    if info.features & GIVES_VIDEO == 0 {
        return None;
    }
    let name = short_name(&String::from_utf8_lossy(&info.card));
    Some(FoundCamera { name: format!("{name} (video{number})"), path: fixed_path(path) })
}

fn read_device_info(path: &Path) -> Option<DeviceInfo> {
    let device = File::open(path).ok()?;
    let mut info = DeviceInfo::default();
    let result = unsafe { libc::ioctl(device.as_raw_fd(), DEVICE_INFO_REQUEST as _, &mut info) };
    (result == 0).then_some(info)
}

fn short_name(card: &str) -> String {
    let card = card.trim_end_matches('\0');
    let name = card.rsplit(": ").next().unwrap_or(card).trim();
    if name.is_empty() { t("camera") } else { name.into() }
}

fn video_number(path: &Path) -> Option<u32> {
    path.file_name()?.to_str()?.strip_prefix("video")?.parse().ok()
}

fn fixed_path(device: &Path) -> PathBuf {
    let mut links = files_in("/dev/v4l/by-path");
    links.sort();
    links
        .into_iter()
        .find(|link| link.canonicalize().is_ok_and(|target| target == device))
        .unwrap_or_else(|| device.to_path_buf())
}

fn files_in(folder: &str) -> Vec<PathBuf> {
    let Ok(files) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    files.flatten().map(|file| file.path()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_info_has_the_right_size() {
        assert_eq!(size_of::<DeviceInfo>(), 104);
    }

    #[test]
    fn makes_short_names() {
        assert_eq!(short_name("FHD Camera: FHD IR Camera\0\0"), "FHD IR Camera");
        assert_eq!(short_name("NVbroadcast\0"), "NVbroadcast");
        assert_eq!(short_name("\0\0"), t("camera"));
    }

    #[test]
    fn reads_only_video_numbers() {
        assert_eq!(video_number(Path::new("/dev/video10")), Some(10));
        assert_eq!(video_number(Path::new("/dev/vga_arbiter")), None);
    }
}
