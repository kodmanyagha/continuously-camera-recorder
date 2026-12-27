use super::frames::FrameSource;
use crate::models::{CameraConfig, VideoSize};
use anyhow::{Context, Result, bail, ensure};
use image::ImageReader;
use std::io::{BufRead, BufReader, Cursor, Read};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, sync_channel};
use std::thread;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(5);
const MAX_FRAME: usize = 16 * 1024 * 1024;

const READY_JPEG: (&[&str], &[&str]) = (&["-input_format", "mjpeg"], &["-c:v", "copy"]);
const MAKE_JPEG: (&[&str], &[&str]) = (&[], &["-c:v", "mjpeg", "-q:v", "3", "-pix_fmt", "yuvj420p"]);

pub struct LocalCamera {
    ffmpeg: Child,
    frames: Receiver<Vec<u8>>,
    size: VideoSize,
}

impl LocalCamera {
    pub fn start(config: &CameraConfig) -> Result<Self> {
        ensure!(config.device.exists(), "Seçili kamera bulunamadı. Takılı mı?");
        Self::start_with(config, READY_JPEG)
            .or_else(|_| Self::start_with(config, MAKE_JPEG))
            .context("Kamera açılamadı. Başka bir program kullanıyor olabilir")
    }

    fn start_with(config: &CameraConfig, (input, output): (&[&str], &[&str])) -> Result<Self> {
        let mut ffmpeg = Command::new("ffmpeg")
            .args(["-loglevel", "error", "-f", "v4l2"])
            .args(input)
            .args(["-video_size", &config.size.to_string(), "-framerate", &config.fps.to_string()])
            .arg("-i")
            .arg(&config.device)
            .args(output)
            .args(["-f", "mpjpeg", "-flush_packets", "1", "pipe:1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .context("ffmpeg çalıştırılamadı. Kurulu mu?")?;
        let video = ffmpeg.stdout.take().context("ffmpeg çıktısı yok")?;
        let mut camera = Self { ffmpeg, frames: read_in_background(video), size: config.size };
        camera.size = picture_size(&camera.next_frame()?)?;
        Ok(camera)
    }
}

impl FrameSource for LocalCamera {
    fn size(&self) -> VideoSize {
        self.size
    }

    fn next_frame(&mut self) -> Result<Vec<u8>> {
        self.frames.recv_timeout(TIMEOUT).context("Kameradan görüntü gelmiyor")
    }
}

impl Drop for LocalCamera {
    fn drop(&mut self) {
        let _ = self.ffmpeg.kill();
        let _ = self.ffmpeg.wait();
    }
}

fn read_in_background(video: impl Read + Send + 'static) -> Receiver<Vec<u8>> {
    let (sender, frames) = sync_channel(4);
    thread::spawn(move || {
        let mut video = BufReader::new(video);
        while let Ok(frame) = read_frame(&mut video) {
            if sender.send(frame).is_err() {
                break;
            }
        }
    });
    frames
}

fn read_frame(video: &mut impl BufRead) -> Result<Vec<u8>> {
    let mut length = 0;
    loop {
        let mut line = String::new();
        if video.read_line(&mut line)? == 0 {
            bail!("görüntü bitti");
        }
        if let Some(value) = line.to_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse()?;
        } else if line.trim().is_empty() && length > 0 {
            break;
        }
    }
    ensure!(length <= MAX_FRAME, "kare çok büyük");
    let mut frame = vec![0; length];
    video.read_exact(&mut frame)?;
    Ok(frame)
}

fn picture_size(jpeg: &[u8]) -> Result<VideoSize> {
    let reader = ImageReader::new(Cursor::new(jpeg)).with_guessed_format()?;
    let (width, height) = reader.into_dimensions()?;
    Ok(VideoSize { width, height })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_frames_one_by_one() {
        let video = b"--ffmpeg\r\nContent-type: image/jpeg\r\nContent-length: 3\r\n\r\nabc\r\n\
            --ffmpeg\r\nContent-type: image/jpeg\r\nContent-length: 2\r\n\r\nde\r\n--ffmpeg\r\n";
        let mut video = &video[..];
        assert_eq!(read_frame(&mut video).unwrap(), b"abc");
        assert_eq!(read_frame(&mut video).unwrap(), b"de");
        assert!(read_frame(&mut video).is_err());
    }
}
