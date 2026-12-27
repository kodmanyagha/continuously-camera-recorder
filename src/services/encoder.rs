use crate::models::{VideoKind, VideoSize};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

const NVENC: &[&str] = &["-c:v", "h264_nvenc", "-preset", "p4", "-rc", "vbr", "-cq", "23", "-b:v", "0"];
const X264: &[&str] = &["-c:v", "libx264", "-preset", "veryfast", "-crf", "22", "-sc_threshold", "0"];

pub const MAX_MEGABITS_PER_SECOND: u64 = 12;
const KEYFRAME_SECONDS: u32 = 2;

const TIME_FILTER: &str = "drawtext=text='%{localtime\\:%d.%m.%Y %T}':font=monospace:fontsize=h/28:\
    fontcolor=white:box=1:boxcolor=black@0.5:boxborderw=6:x=w-tw-h/36:y=h-th-h/36";

pub fn video_args(kind: VideoKind, show_time: bool) -> Vec<String> {
    let mut filter = fit_filter(kind.size);
    if show_time {
        filter = format!("{filter},{TIME_FILTER}");
    }
    let mut args = vec!["-vf".into(), filter];
    args.extend(["-fps_mode".into(), "cfr".into(), "-r".into(), kind.fps.to_string()]);
    args.extend(encoder_args().iter().map(|arg| arg.to_string()));
    args.extend(["-maxrate".into(), format!("{MAX_MEGABITS_PER_SECOND}M")]);
    args.extend(["-bufsize".into(), format!("{}M", MAX_MEGABITS_PER_SECOND * 2)]);
    args.extend(["-bf".into(), "0".into(), "-g".into(), (kind.fps * KEYFRAME_SECONDS).to_string()]);
    args
}

fn encoder_args() -> &'static [&'static str] {
    static ENCODER_ARGS: OnceLock<&[&str]> = OnceLock::new();
    ENCODER_ARGS.get_or_init(|| if nvenc_works() { NVENC } else { X264 })
}

fn nvenc_works() -> bool {
    Command::new("ffmpeg")
        .args(["-loglevel", "error", "-f", "lavfi", "-i", "color=black:s=256x256:d=0.1"])
        .args(["-c:v", "h264_nvenc", "-f", "null", "-"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn fit_filter(size: VideoSize) -> String {
    let VideoSize { width, height } = size;
    format!(
        "scale={width}:{height}:force_original_aspect_ratio=decrease:out_range=tv,\
         pad={width}:{height}:(ow-iw)/2:(oh-ih)/2,setsar=1,format=yuv420p"
    )
}
