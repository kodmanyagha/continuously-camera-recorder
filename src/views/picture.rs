use super::camera_bar::add_button;
use crate::language::t;
use crate::models::CameraState;
use crate::views::main_window::MainWindow;
use gpui_kit::component::v_flex;
use gpui_kit::*;
use std::sync::Arc;

pub fn state_text(state: &CameraState) -> String {
    match state {
        CameraState::Connecting | CameraState::Working(_) => t("connecting_to_camera"),
        CameraState::Retrying(reason) => format!("{reason}\n{}", t("trying_again")),
        CameraState::Stopped => t("recording_stopped"),
    }
}

impl MainWindow {
    pub fn render_picture(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let area =
            v_flex().flex_1().min_h_0().items_center().justify_center().bg(black()).text_color(white());
        if self.settings.cameras.is_empty() {
            return area.gap_4().child(t("add_camera_first")).child(add_button("add-first-camera", cx));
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
