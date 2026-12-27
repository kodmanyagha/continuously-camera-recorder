use super::{CameraConfig, VideoFormat};
use crate::language::Language;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: Language,
    pub format: VideoFormat,
    pub folder: PathBuf,
    pub show_time: bool,
    pub selected: String,
    pub cameras: Vec<CameraConfig>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecordPlan {
    pub camera: CameraConfig,
    pub parts_folder: PathBuf,
    pub keep: Duration,
    pub show_time: bool,
}

impl Settings {
    pub fn plan(&self) -> Option<RecordPlan> {
        let camera = self.selected_camera()?.clone();
        let parts_folder = self.parts_folder(&camera.id);
        let keep = Duration::from_secs(camera.minutes * 60);
        Some(RecordPlan { camera, parts_folder, keep, show_time: self.show_time })
    }

    pub fn selected_camera(&self) -> Option<&CameraConfig> {
        self.cameras.iter().find(|camera| camera.id == self.selected)
    }

    pub fn parts_folder(&self, camera_id: &str) -> PathBuf {
        self.folder.join("parts").join(camera_id)
    }

    pub fn add_or_update_camera(&mut self, camera: CameraConfig) {
        if self.selected_camera().is_none() {
            self.selected = camera.id.clone();
        }
        match self.cameras.iter_mut().find(|old| old.id == camera.id) {
            Some(old) => *old = camera,
            None => self.cameras.push(camera),
        }
    }

    pub fn remove_camera(&mut self, id: &str) {
        self.cameras.retain(|camera| camera.id != id);
        if self.selected_camera().is_none() {
            self.selected = self.cameras.first().map(|camera| camera.id.clone()).unwrap_or_default();
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        let videos = dirs::video_dir().or_else(dirs::home_dir).unwrap_or_else(|| PathBuf::from("."));
        Self {
            language: Language::of_system(),
            format: VideoFormat::Mp4,
            folder: videos.join("Continuously Camera Recorder"),
            show_time: true,
            selected: String::new(),
            cameras: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera(id: &str) -> CameraConfig {
        CameraConfig { id: id.into(), ..Default::default() }
    }

    #[test]
    fn records_nothing_without_a_camera() {
        assert_eq!(Settings::default().plan(), None);
    }

    #[test]
    fn first_camera_is_selected_and_others_wait() {
        let mut settings = Settings::default();
        settings.add_or_update_camera(camera("a"));
        settings.add_or_update_camera(camera("b"));
        assert_eq!(settings.plan().unwrap().camera.id, "a");
    }

    #[test]
    fn removing_the_selected_camera_picks_another() {
        let mut settings = Settings::default();
        settings.add_or_update_camera(camera("a"));
        settings.add_or_update_camera(camera("b"));
        settings.remove_camera("a");
        assert_eq!(settings.selected, "b");
        settings.remove_camera("b");
        assert_eq!(settings.plan(), None);
    }
}
