use crate::models::VideoKind;
use anyhow::Result;
use parking_lot::Mutex;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub static PARTS_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub path: PathBuf,
    pub start: SystemTime,
    pub end: SystemTime,
    pub kind: VideoKind,
}

pub fn part_name(kind: VideoKind) -> String {
    format!("%s_{kind}.ts")
}

pub fn list(folder: &Path) -> Vec<Part> {
    let Ok(files) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut parts: Vec<Part> = files.flatten().filter_map(|file| read_part(file.path())).collect();
    parts.sort_by_key(|part| part.start);
    parts
}

fn read_part(path: PathBuf) -> Option<Part> {
    let name = path.file_name()?.to_str()?.strip_suffix(".ts")?;
    let (seconds, kind) = name.split_once('_')?;
    let start = UNIX_EPOCH + Duration::from_secs(seconds.parse().ok()?);
    let kind = VideoKind::read(kind)?;
    let info = path.metadata().ok()?;
    let end = info.modified().ok()?;
    (info.len() > 0).then_some(Part { path, start, end, kind })
}

pub fn split_old(parts: Vec<Part>, keep: Duration) -> (Vec<Part>, Vec<Part>) {
    let Some(newest) = parts.iter().map(|part| part.end).max() else {
        return (Vec::new(), Vec::new());
    };
    parts.into_iter().partition(|part| part.end + keep > newest)
}

pub fn delete_old(folder: &Path, keep: Duration) -> Result<()> {
    let Some(_lock) = PARTS_LOCK.try_lock() else {
        return Ok(());
    };
    for part in split_old(list(folder), keep).1 {
        match std::fs::remove_file(part.path) {
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            result => result?,
        }
    }
    Ok(())
}

pub fn total_time(parts: &[Part]) -> Duration {
    parts.iter().filter_map(|part| part.end.duration_since(part.start).ok()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::VideoSize;

    const KEEP: Duration = Duration::from_secs(900);
    const KIND: VideoKind = VideoKind { size: VideoSize { width: 1280, height: 720 }, fps: 30 };

    fn part(start: u64) -> Part {
        let start = UNIX_EPOCH + Duration::from_secs(start);
        let end = start + Duration::from_secs(10);
        Part { path: "x.ts".into(), start, end, kind: KIND }
    }

    #[test]
    fn keeps_exactly_fifteen_minutes() {
        let parts: Vec<Part> = (0..200).map(|i| part(i * 10)).collect();
        let (keep, old) = split_old(parts, KEEP);
        assert_eq!(total_time(&keep), KEEP);
        assert_eq!(old.len(), 110);
    }

    #[test]
    fn drops_old_parts_after_a_long_break() {
        let (keep, old) = split_old(vec![part(0), part(5000)], KEEP);
        assert_eq!((keep, old), (vec![part(5000)], vec![part(0)]));
    }

    #[test]
    fn reads_only_part_files() {
        let folder = tempfile::tempdir().unwrap();
        for name in ["1766858400_1280x720_30fps.ts", "list.txt", "notes.ts"] {
            std::fs::write(folder.path().join(name), "x").unwrap();
        }
        let parts = list(folder.path());
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].kind, KIND);
    }

    #[test]
    fn a_missing_folder_is_not_an_error() {
        let root = tempfile::tempdir().unwrap();
        let missing = root.path().join("parts");
        assert!(list(&missing).is_empty());
        assert!(delete_old(&missing, KEEP).is_ok());
    }
}
