use crate::language::{t, t_with};
use crate::services::clip;
use crate::views::main_window::MainWindow;
use anyhow::Result;
use gpui_kit::{Context, Window};
use std::path::PathBuf;

impl MainWindow {
    pub fn save_clip(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.saving {
            return;
        }
        self.saving = true;
        cx.notify();
        let settings = self.settings.clone();
        let work = cx.background_executor().spawn(async move { clip::save(&settings) });
        cx.spawn_in(window, async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |this, cx| this.on_save_done(cx));
            let _ = this.update_in(cx, |this, window, cx| this.show_save_result(result, window, cx));
        })
        .detach();
    }

    fn on_save_done(&mut self, cx: &mut Context<Self>) {
        self.saving = false;
        cx.notify();
    }

    fn show_save_result(&self, result: Result<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        match result {
            Ok(video) => {
                self.show_success(t_with("saved", &[("file", &video.display().to_string())]), window, cx)
            }
            Err(e) => self.show_error(t_with("save_failed", &[("reason", &format!("{e:#}"))]), window, cx),
        }
    }

    pub fn open_last_video(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match clip::last_video(&self.settings.folder) {
            Some(video) => cx.reveal_path(&video),
            None => self.show_error(t("no_saved_video"), window, cx),
        }
    }

    pub fn open_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let folder = &self.settings.folder;
        match std::fs::create_dir_all(folder) {
            Ok(()) => cx.open_with_system(folder),
            Err(e) => self.show_error(t_with("folder_failed", &[("reason", &e.to_string())]), window, cx),
        }
    }
}
