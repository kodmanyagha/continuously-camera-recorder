use super::ui::small_text;
use crate::language::{t, t_with};
use gpui_kit::component::button::Button;
use gpui_kit::component::{WindowExt as _, v_flex};
use gpui_kit::*;
use std::sync::Arc;

const ICON: &[u8] = include_bytes!("../../install/icon.svg");
const VERSION: &str = env!("CARGO_PKG_VERSION");
const SOURCE_CODE: &str = env!("CARGO_PKG_REPOSITORY");

pub fn open(window: &mut Window, cx: &mut App) {
    let icon = Arc::new(Image::from_bytes(ImageFormat::Svg, ICON.to_vec()));
    window.open_dialog(cx, move |dialog, _, cx| {
        let content = v_flex()
            .items_center()
            .gap_3()
            .pb_2()
            .child(img(icon.clone()).size(px(96.)))
            .child(div().text_lg().child("Continuously Camera Recorder"))
            .child(small_text(t_with("version", &[("version", VERSION)]), cx))
            .child(div().text_sm().text_center().child(t("about_text")))
            .child(source_code_button());
        dialog.title(t("about")).w(px(420.)).child(content)
    });
}

fn source_code_button() -> Button {
    Button::new("source-code").outline().label(t("source_code")).on_click(|_, _, cx| cx.open_url(SOURCE_CODE))
}
