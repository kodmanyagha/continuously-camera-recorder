use super::VideoSize;

#[derive(Debug, Clone, PartialEq)]
pub enum CameraState {
    Connecting,
    Working(VideoSize),
    Retrying(String),
    Stopped,
}
