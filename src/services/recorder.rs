use super::{encoder, parts};
use crate::language::{t, t_with};
use crate::models::{VideoKind, VideoSize};
use anyhow::{Context, Result};
use std::io::Write;
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};

const PART_SECONDS: &str = "10";

pub struct Recorder {
    ffmpeg: Child,
    input: Option<ChildStdin>,
}

impl Recorder {
    pub fn start(folder: &Path, size: VideoSize, fps: u32, show_time: bool) -> Result<Self> {
        std::fs::create_dir_all(folder).with_context(|| {
            t_with("recording_folder_failed", &[("folder", &folder.display().to_string())])
        })?;
        let kind = VideoKind { size: make_even(size), fps };
        let mut ffmpeg = Command::new("ffmpeg")
            .args(["-loglevel", "error", "-y"])
            .args(["-use_wallclock_as_timestamps", "1", "-f", "mjpeg", "-i", "pipe:0"])
            .args(encoder::video_args(kind, show_time))
            .args(["-f", "segment", "-segment_time", PART_SECONDS, "-segment_format", "mpegts"])
            .args(["-segment_format_options", "flush_packets=1"])
            .args(["-reset_timestamps", "1", "-strftime", "1"])
            .arg(folder.join(parts::part_name(kind)))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .with_context(|| t("ffmpeg_failed"))?;
        let input = ffmpeg.stdin.take();
        Ok(Self { ffmpeg, input })
    }

    pub fn write(&mut self, frame: &[u8]) -> Result<()> {
        let input = self.input.as_mut().with_context(|| t("recorder_closed"))?;
        input.write_all(frame).with_context(|| t("recorder_stopped"))
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.input.take();
        let _ = self.ffmpeg.wait();
    }
}

pub fn max_gigabytes(minutes: u64) -> f64 {
    (minutes * 60 * encoder::MAX_MEGABITS_PER_SECOND) as f64 / 8.0 / 1000.0
}

fn make_even(size: VideoSize) -> VideoSize {
    VideoSize { width: (size.width & !1).max(2), height: (size.height & !1).max(2) }
}
