use crate::language::{t, t_with};
use crate::models::{CameraConfig, CameraState};
use crate::views::main_window::MainWindow;
use anyhow::{Result, ensure};
use gpui_kit::{Context, Window};

impl MainWindow {
    pub fn select_camera(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        if id == self.settings.selected {
            return;
        }
        self.settings.selected = id;
        self.save_settings(window, cx);
        self.start_camera(cx);
    }

    pub fn add_or_update_camera(
        &mut self,
        camera: CameraConfig,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        let same_name = |other: &CameraConfig| other.name == camera.name && other.id != camera.id;
        ensure!(!self.settings.cameras.iter().any(same_name), t("name_used"));
        let (old_plan, old_count) = (self.settings.plan(), self.settings.cameras.len());
        let name = camera.name.clone();
        self.settings.add_or_update_camera(camera);
        self.save_settings(window, cx);
        let is_first = old_count == 0;
        let is_new = self.settings.cameras.len() > old_count;
        let is_recording = self.state != CameraState::Stopped;
        if is_first || (is_recording && self.settings.plan() != old_plan) {
            self.start_camera(cx);
        }
        if is_new && !is_first {
            self.show_success(t_with("camera_added", &[("name", &name)]), window, cx);
        }
        cx.notify();
        Ok(())
    }

    pub fn delete_camera(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let parts = self.settings.parts_folder(id);
        let was_selected = self.settings.selected == id;
        self.settings.remove_camera(id);
        self.save_settings(window, cx);
        let old = if was_selected { self.camera.take() } else { None };
        cx.background_executor()
            .spawn(async move {
                if let Some(old) = old {
                    old.wait();
                }
                let _ = std::fs::remove_dir_all(parts);
            })
            .detach();
        if was_selected {
            self.start_camera(cx);
        }
        cx.notify();
    }
}
