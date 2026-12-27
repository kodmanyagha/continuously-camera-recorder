use crate::language::{t, t_with};
use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub fn join(files: &[PathBuf], args: &[String], list_file: &Path, video: &Path) -> Result<()> {
    std::fs::write(list_file, list_text(files))?;
    let output = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-y", "-f", "concat", "-safe", "0", "-i"])
        .arg(list_file)
        .args(args)
        .arg(video)
        .stdin(Stdio::null())
        .output()
        .with_context(|| t("ffmpeg_failed"))?;
    let _ = std::fs::remove_file(list_file);
    if !output.status.success() {
        let _ = std::fs::remove_file(video);
        let reason = String::from_utf8_lossy(&output.stderr);
        bail!(t_with("join_failed", &[("reason", reason.trim())]));
    }
    Ok(())
}

fn list_text(files: &[PathBuf]) -> String {
    files
        .iter()
        .map(|file| format!("file '{}'\n", file.display().to_string().replace('\'', r"'\''")))
        .collect()
}
