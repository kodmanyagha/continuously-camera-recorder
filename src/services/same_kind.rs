use super::parts::Part;
use super::{encoder, ffmpeg};
use crate::models::VideoKind;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub fn best_kind(parts: &[Part]) -> Option<VideoKind> {
    parts.iter().map(|part| part.kind).max_by_key(VideoKind::quality)
}

pub fn make_same_kind(parts: &[Part], kind: VideoKind, folder: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for group in parts.chunk_by(|a, b| a.kind == b.kind) {
        let paths: Vec<PathBuf> = group.iter().map(|part| part.path.clone()).collect();
        if group[0].kind == kind {
            files.extend(paths);
        } else {
            let new_file = folder.join(format!("{}.ts", files.len()));
            ffmpeg::join(&paths, &encoder::video_args(kind, false), &folder.join("list.txt"), &new_file)?;
            files.push(new_file);
        }
    }
    Ok(files)
}
