use super::parts::{self, Part};
use super::{ffmpeg, same_kind};
use crate::language::t;
use crate::models::{Settings, VideoFormat};
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub fn save(settings: &Settings) -> Result<PathBuf> {
    let plan = settings.plan().with_context(|| t("camera_first"))?;
    let _lock = parts::PARTS_LOCK.lock();
    let (parts, _) = parts::split_old(parts::list(&plan.parts_folder), plan.keep);
    let work_folder = plan.parts_folder.join("work");
    let _ = std::fs::remove_dir_all(&work_folder);
    std::fs::create_dir_all(&work_folder)?;
    let result = make_video(&parts, &work_folder, &plan.camera.file_name(), settings);
    let _ = std::fs::remove_dir_all(&work_folder);
    result
}

fn make_video(parts: &[Part], work_folder: &Path, name: &str, settings: &Settings) -> Result<PathBuf> {
    let kind = same_kind::best_kind(parts).with_context(|| t("nothing_to_save"))?;
    let files = same_kind::make_same_kind(parts, kind, work_folder)?;
    let time = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S");
    let extension = settings.format.extension();
    let video = settings.folder.join(format!("{name}_{time}_{kind}.{extension}"));
    ffmpeg::join(&files, &copy_args(settings.format), &work_folder.join("list.txt"), &video)?;
    Ok(video)
}

pub fn last_video(folder: &Path) -> Option<PathBuf> {
    let files = std::fs::read_dir(folder).ok()?.flatten().map(|file| file.path());
    files
        .filter(|path| is_video(path))
        .max_by_key(|path| path.metadata().and_then(|info| info.modified()).ok())
}

fn is_video(path: &Path) -> bool {
    let extension = path.extension().and_then(|extension| extension.to_str());
    VideoFormat::CHOICES.iter().any(|format| Some(format.extension()) == extension)
}

fn copy_args(format: VideoFormat) -> Vec<String> {
    let args: &[&str] = match format {
        VideoFormat::Mp4 | VideoFormat::Mov => &["-c", "copy", "-movflags", "+faststart"],
        VideoFormat::Mkv => &["-c", "copy"],
    };
    args.iter().map(|arg| arg.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{CameraConfig, VideoKind, VideoSize};
    use crate::services::encoder;
    use std::process::Command;
    use std::time::{Duration, SystemTime};

    fn make_part(folder: &Path, start: u64, kind: VideoKind) {
        let status = Command::new("ffmpeg")
            .args(["-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=320x240:r=30:d=2"])
            .args(encoder::video_args(kind, false))
            .arg(folder.join(format!("{start}_{kind}.ts")))
            .status();
        assert!(status.unwrap().success());
    }

    fn video_info(video: &Path) -> Vec<u32> {
        let output = Command::new("ffprobe")
            .args(["-v", "error", "-count_frames", "-show_entries", "stream=width,height,nb_read_frames"])
            .args(["-of", "csv=p=0"])
            .arg(video)
            .output();
        let text = String::from_utf8(output.unwrap().stdout).unwrap();
        let first_line = text.lines().next().unwrap().trim_end_matches(',');
        first_line.split(',').map(|number| number.parse().unwrap()).collect()
    }

    #[test]
    fn different_sizes_become_one_video() {
        let folder = tempfile::tempdir().unwrap();
        let mut settings = Settings { folder: folder.path().into(), ..Default::default() };
        settings.add_or_update_camera(CameraConfig { id: "a".into(), ..Default::default() });
        let parts = settings.parts_folder("a");
        std::fs::create_dir_all(&parts).unwrap();
        let kind = |width, height| VideoKind { size: VideoSize { width, height }, fps: 15 };
        make_part(&parts, 1000, kind(640, 480));
        make_part(&parts, 1010, kind(1280, 720));
        make_part(&parts, 1020, kind(640, 480));
        let frames: u32 = parts::list(&parts).iter().map(|part| video_info(&part.path)[2]).sum();
        assert_eq!(video_info(&save(&settings).unwrap()), [1280, 720, frames]);
    }

    #[test]
    fn finds_the_newest_video() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(last_video(folder.path()), None);
        for (name, age) in [("old.mp4", 20), ("new.mkv", 10), ("note.txt", 0)] {
            let file = std::fs::File::create(folder.path().join(name)).unwrap();
            file.set_modified(SystemTime::now() - Duration::from_secs(age)).unwrap();
        }
        assert_eq!(last_video(folder.path()), Some(folder.path().join("new.mkv")));
    }
}
