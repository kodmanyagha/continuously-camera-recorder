use super::settings_dialog;
use super::ui::{small_text, time_text};
use crate::models::CameraState;
use crate::views::main_window::MainWindow;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Disableable as _, h_flex, v_flex};
use gpui_kit::*;

impl MainWindow {
    pub fn render_bottom_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .p_3()
            .gap_2()
            .border_t_1()
            .border_color(cx.theme().border)
            .child(self.status(cx))
            .child(self.camera_button(cx))
            .child(folder_button(cx))
            .child(settings_button(cx))
            .child(last_video_button(cx))
            .child(self.save_button(cx))
    }

    fn status(&self, cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        let (color, text) = match &self.state {
            CameraState::Connecting => (theme.warning, "Bağlanıyor".to_string()),
            CameraState::Working(size) => (theme.danger, format!("Kaydediliyor · {size}")),
            CameraState::Retrying(_) => (theme.warning, "Bağlantı yok".to_string()),
            CameraState::Stopped if self.camera.is_none() => {
                (theme.muted_foreground, "Kamera yok".to_string())
            }
            CameraState::Stopped => (theme.muted_foreground, "Durduruldu".to_string()),
        };
        let limit = self.settings.selected_camera().map_or(0, |camera| camera.minutes * 60);
        let ready = format!("Hazır: {} / {}", time_text(self.ready_seconds), time_text(limit));
        let title = h_flex()
            .gap_2()
            .child(div().size(px(10.)).rounded_full().bg(color))
            .child(div().text_sm().child(text));
        v_flex().flex_1().min_w_0().child(title).child(small_text(ready, cx))
    }

    fn camera_button(&self, cx: &mut Context<Self>) -> Button {
        let button = Button::new("camera").outline();
        if self.state == CameraState::Stopped {
            button
                .label("Başlat")
                .disabled(self.settings.selected_camera().is_none())
                .on_click(cx.listener(|this, _, _, cx| this.start_camera(cx)))
        } else {
            button.label("Durdur").on_click(cx.listener(|this, _, _, cx| this.stop_camera(cx)))
        }
    }

    fn save_button(&self, cx: &mut Context<Self>) -> Button {
        Button::new("save")
            .primary()
            .label("Kaydı Kalıcı Yap")
            .loading(self.saving)
            .disabled(self.saving || self.ready_seconds == 0)
            .on_click(cx.listener(|this, _, window, cx| this.save_clip(window, cx)))
    }
}

fn folder_button(cx: &mut Context<MainWindow>) -> Button {
    Button::new("folder")
        .outline()
        .label("Klasörü aç")
        .on_click(cx.listener(|this, _, window, cx| this.open_folder(window, cx)))
}

fn last_video_button(cx: &mut Context<MainWindow>) -> Button {
    Button::new("last-video")
        .outline()
        .label("Son kaydı aç")
        .on_click(cx.listener(|this, _, window, cx| this.open_last_video(window, cx)))
}

fn settings_button(cx: &mut Context<MainWindow>) -> Button {
    Button::new("settings")
        .outline()
        .label("Ayarlar")
        .on_click(cx.listener(|this, _, window, cx| settings_dialog::open(this, window, cx)))
}
