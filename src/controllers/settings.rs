use crate::language::t_with;
use crate::models::{CameraState, Settings};
use crate::services;
use crate::views::main_window::MainWindow;
use gpui_kit::{Context, Window};

impl MainWindow {
    pub fn apply_settings(&mut self, new: Settings, window: &mut Window, cx: &mut Context<Self>) {
        let old_plan = self.settings.plan();
        self.settings = new;
        self.save_settings(window, cx);
        if self.state != CameraState::Stopped && self.settings.plan() != old_plan {
            self.start_camera(cx);
        }
        cx.notify();
    }

    pub fn save_settings(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.use_language(window, cx);
        if let Err(e) = services::settings::save(&self.settings) {
            self.show_error(t_with("settings_failed", &[("reason", &format!("{e:#}"))]), window, cx);
        }
    }
}
