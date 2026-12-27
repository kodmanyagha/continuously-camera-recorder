use crate::language::t_with;
use crate::models::Settings;
use anyhow::{Context, Result};
use std::path::PathBuf;

fn file_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("continuously-camera-recorder")
        .join("settings.toml")
}

pub fn load() -> Result<Settings> {
    let path = file_path();
    if !path.exists() {
        return Ok(Settings::default());
    }
    let text = std::fs::read_to_string(&path)?;
    toml::from_str(&text)
        .with_context(|| t_with("settings_file_wrong", &[("file", &path.display().to_string())]))
}

pub fn save(settings: &Settings) -> Result<()> {
    let path = file_path();
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(&path, toml::to_string_pretty(settings)?)
        .with_context(|| t_with("settings_file_failed", &[("file", &path.display().to_string())]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::CameraConfig;

    #[test]
    fn saved_settings_load_the_same() {
        let mut settings = Settings::default();
        settings.add_or_update_camera(CameraConfig {
            id: "1".into(),
            name: "Mutfak".into(),
            ..Default::default()
        });
        let text = toml::to_string_pretty(&settings).unwrap();
        assert_eq!(toml::from_str::<Settings>(&text).unwrap(), settings);
    }
}
