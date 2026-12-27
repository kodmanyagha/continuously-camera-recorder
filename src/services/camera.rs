use super::preview::Preview;
use super::recorder::Recorder;
use super::{frames, parts};
use crate::models::{CameraConfig, CameraState, RecordPlan, VideoSize};
use anyhow::Result;
use gpui_kit::RenderImage;
use parking_lot::Mutex;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const RETRY_WAIT: Duration = Duration::from_secs(2);
const CHECK_EVERY: Duration = Duration::from_secs(1);

struct SharedState {
    stop: AtomicBool,
    state: Mutex<CameraState>,
    picture: Mutex<Option<Arc<RenderImage>>>,
}

pub struct Camera {
    shared: Arc<SharedState>,
    thread: Option<JoinHandle<()>>,
}

impl Camera {
    pub fn start(plan: RecordPlan, old: Vec<Camera>) -> Self {
        Self::start_thread(old, move |shared| record(&plan, shared))
    }

    pub fn start_without_recording(config: CameraConfig, old: Vec<Camera>) -> Self {
        Self::start_thread(old, move |shared| show(&config, shared))
    }

    fn start_thread(
        old: Vec<Camera>,
        work: impl Fn(&Arc<SharedState>) -> Result<()> + Send + 'static,
    ) -> Self {
        let shared = Arc::new(SharedState {
            stop: AtomicBool::new(false),
            state: Mutex::new(CameraState::Connecting),
            picture: Mutex::new(None),
        });
        let for_thread = shared.clone();
        let thread = thread::spawn(move || {
            old.into_iter().for_each(Camera::wait);
            run(work, &for_thread);
        });
        Self { shared, thread: Some(thread) }
    }

    pub fn stop(&self) {
        self.shared.stop.store(true, Ordering::Relaxed);
    }

    pub fn wait(mut self) {
        self.stop();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }

    pub fn state(&self) -> CameraState {
        self.shared.state.lock().clone()
    }

    pub fn take_picture(&self) -> Option<Arc<RenderImage>> {
        self.shared.picture.lock().take()
    }
}

impl Drop for Camera {
    fn drop(&mut self) {
        self.stop();
    }
}

impl SharedState {
    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    fn set_state(&self, state: CameraState) {
        let mut current = self.state.lock();
        if *current != state {
            log_state(&state);
            *current = state;
        }
    }
}

fn log_state(state: &CameraState) {
    match state {
        CameraState::Connecting => tracing::info!("kameraya bağlanılıyor"),
        CameraState::Working(size) => tracing::info!("kamera çalışıyor: {size}"),
        CameraState::Retrying(reason) => tracing::warn!("kamera hatası, yeniden denenecek: {reason}"),
        CameraState::Stopped => tracing::info!("kamera durdu"),
    }
}

fn run(work: impl Fn(&Arc<SharedState>) -> Result<()>, shared: &Arc<SharedState>) {
    while !shared.stopped() {
        if let Err(error) = work(shared) {
            shared.set_state(CameraState::Retrying(error.to_string()));
            wait_before_retry(shared);
        }
    }
    shared.set_state(CameraState::Stopped);
}

fn record(plan: &RecordPlan, shared: &Arc<SharedState>) -> Result<()> {
    let folder = &plan.parts_folder;
    let mut camera = frames::open(&plan.camera)?;
    let size = camera.size();
    let mut recorder = start_recorder(plan, size)?;
    let preview = start_preview(shared);
    let mut last_check = Instant::now();
    while !shared.stopped() {
        let frame = camera.next_frame()?;
        let written = recorder.write(&frame);
        if (written.is_err() || last_check.elapsed() > CHECK_EVERY) && !folder.exists() {
            drop(recorder);
            recorder = start_recorder(plan, size)?;
            continue;
        }
        written?;
        if shared.picture.lock().is_none() {
            preview.send(frame);
        }
        shared.set_state(CameraState::Working(size));
        if last_check.elapsed() > CHECK_EVERY {
            parts::delete_old(folder, plan.keep)?;
            last_check = Instant::now();
        }
    }
    Ok(())
}

fn show(config: &CameraConfig, shared: &Arc<SharedState>) -> Result<()> {
    let mut camera = frames::open(config)?;
    let preview = start_preview(shared);
    while !shared.stopped() {
        let frame = camera.next_frame()?;
        if shared.picture.lock().is_none() {
            preview.send(frame);
        }
        shared.set_state(CameraState::Working(camera.size()));
    }
    Ok(())
}

fn start_recorder(plan: &RecordPlan, size: VideoSize) -> Result<Recorder> {
    Recorder::start(&plan.parts_folder, size, plan.camera.fps, plan.show_time)
}

fn start_preview(shared: &Arc<SharedState>) -> Preview {
    let shared = shared.clone();
    Preview::start(move |picture| *shared.picture.lock() = Some(picture))
}

fn wait_before_retry(shared: &SharedState) {
    let start = Instant::now();
    while start.elapsed() < RETRY_WAIT && !shared.stopped() {
        thread::sleep(Duration::from_millis(100));
    }
}
