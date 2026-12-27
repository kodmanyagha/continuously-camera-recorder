use crate::models::AppEvent;
use async_channel::Sender;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::thread;

fn socket_path() -> PathBuf {
    dirs::runtime_dir()
        .or_else(dirs::cache_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("continuously-camera-recorder.sock")
}

pub fn show_running_app() -> bool {
    UnixStream::connect(socket_path()).is_ok()
}

pub fn listen(events: Sender<AppEvent>) {
    let path = socket_path();
    let _ = std::fs::remove_file(&path);
    let listener = match UnixListener::bind(&path) {
        Ok(listener) => listener,
        Err(error) => return tracing::warn!("tek kopya kontrolü çalışmıyor: {error}"),
    };
    thread::spawn(move || {
        for _ in listener.incoming().flatten() {
            let _ = events.try_send(AppEvent::Show);
        }
    });
}
