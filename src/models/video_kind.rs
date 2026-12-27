use super::VideoSize;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoKind {
    pub size: VideoSize,
    pub fps: u32,
}

impl VideoKind {
    pub fn read(text: &str) -> Option<Self> {
        let (size, fps) = text.strip_suffix("fps")?.split_once('_')?;
        let (width, height) = size.split_once('x')?;
        let size = VideoSize { width: width.parse().ok()?, height: height.parse().ok()? };
        Some(Self { size, fps: fps.parse().ok()? })
    }

    pub fn quality(&self) -> (u32, u32) {
        (self.size.width * self.size.height, self.fps)
    }
}

impl fmt::Display for VideoKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}_{}fps", self.size, self.fps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_its_own_text() {
        let kind = VideoKind { size: VideoSize { width: 1280, height: 720 }, fps: 30 };
        assert_eq!(VideoKind::read(&kind.to_string()), Some(kind));
        assert_eq!(VideoKind::read("notes"), None);
    }
}
