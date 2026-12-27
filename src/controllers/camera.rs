use crate::models::{CameraConfig, CameraState, Settings};
use crate::services::camera::Camera;
use crate::services::parts;
use crate::views::main_window::MainWindow;
use gpui_kit::{Context, Task, Window};
use std::time::Duration;

const REFRESH: Duration = Duration::from_millis(16);
const COUNT_EVERY: Duration = Duration::from_secs(1);

impl MainWindow {
    pub fn start_camera(&mut self, cx: &mut Context<Self>) {
        let old = self.camera.take().into_iter().chain(self.old_preview.take()).collect();
        self.camera = self.settings.plan().map(|plan| Camera::start(plan, old));
        self.ready_seconds = 0;
        cx.notify();
    }

    pub fn stop_camera(&mut self, cx: &mut Context<Self>) {
        if let Some(camera) = &self.camera {
            camera.stop();
        }
        cx.notify();
    }

    pub fn stop_preview(&mut self, preview: Option<Camera>) {
        if let Some(preview) = &preview {
            preview.stop();
        }
        self.old_preview = preview;
    }

    pub fn is_using(&self, camera: &CameraConfig) -> bool {
        let selected = self.settings.selected_camera();
        self.state != CameraState::Stopped && selected.is_some_and(|selected| selected.same_device(camera))
    }

    pub fn watch_camera(window: &mut Window, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(REFRESH).await;
                if this.update_in(cx, |this, window, cx| this.refresh(window, cx)).is_err() {
                    break;
                }
            }
        })
    }

    fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (state, picture) = match &self.camera {
            Some(camera) => (camera.state(), camera.take_picture()),
            None => (CameraState::Stopped, None),
        };
        if state != self.state {
            self.state = state;
            cx.notify();
        }
        if !matches!(self.state, CameraState::Working(_)) {
            self.show_picture(None, window, cx);
        } else if picture.is_some() {
            self.show_picture(picture, window, cx);
        }
    }

    pub fn watch_ready_time(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            while let Ok(settings) = this.update(cx, |this, _| this.settings.clone()) {
                let seconds = cx.background_executor().spawn(async move { ready_seconds(&settings) }).await;
                let _ = this.update(cx, |this, cx| this.set_ready_seconds(seconds, cx));
                cx.background_executor().timer(COUNT_EVERY).await;
            }
        })
    }

    fn set_ready_seconds(&mut self, seconds: u64, cx: &mut Context<Self>) {
        if seconds != self.ready_seconds {
            self.ready_seconds = seconds;
            cx.notify();
        }
    }
}

fn ready_seconds(settings: &Settings) -> u64 {
    let Some(plan) = settings.plan() else {
        return 0;
    };
    let (parts, _) = parts::split_old(parts::list(&plan.parts_folder), plan.keep);
    parts::total_time(&parts).min(plan.keep).as_secs()
}
