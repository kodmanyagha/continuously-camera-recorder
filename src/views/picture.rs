use super::camera_bar::add_button;
use crate::models::CameraState;
use crate::views::main_window::MainWindow;
use gpui_kit::component::v_flex;
use gpui_kit::*;
use std::sync::Arc;

pub fn state_text(state: &CameraState) -> String {
    match state {
        CameraState::Connecting | CameraState::Working(_) => "Kameraya bağlanılıyor...".into(),
        CameraState::Retrying(reason) => format!("{reason}\nYeniden deneniyor..."),
        CameraState::Stopped => "Kayıt durduruldu.".into(),
    }
}

impl MainWindow {
    pub fn render_picture(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let area =
            v_flex().flex_1().min_h_0().items_center().justify_center().bg(black()).text_color(white());
        if self.settings.cameras.is_empty() {
            return area
                .gap_4()
                .child("Henüz kamera eklenmedi. Kayıt için önce bir kamera ekle.")
                .child(add_button("add-first-camera", cx));
        }
        match &self.picture {
            Some(picture) => area.child(img(picture.clone()).size_full().object_fit(ObjectFit::Contain)),
            None => area.p_6().child(div().text_center().child(state_text(&self.state))),
        }
    }

    pub fn show_picture(
        &mut self,
        picture: Option<Arc<RenderImage>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.picture.is_none() && picture.is_none() {
            return;
        }
        if let Some(old) = std::mem::replace(&mut self.picture, picture) {
            cx.drop_image(old, Some(window));
        }
        cx.notify();
    }
}
