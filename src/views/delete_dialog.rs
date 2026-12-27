use super::dialog_buttons::dialog_buttons;
use crate::language::{t, t_with};
use crate::models::CameraConfig;
use crate::views::main_window::MainWindow;
use gpui_kit::component::WindowExt as _;
use gpui_kit::*;

pub fn open(camera: &CameraConfig, window: &mut Window, cx: &mut Context<MainWindow>) {
    let (id, main) = (camera.id.clone(), cx.entity().downgrade());
    let title = t_with("delete_question", &[("name", &camera.name)]);
    window.open_dialog(cx, move |dialog, _, _| {
        let (id, main) = (id.clone(), main.clone());
        dialog.title(title.clone()).w(px(440.)).child(t("delete_warning")).footer(dialog_buttons(
            t("delete"),
            move |window, cx| {
                let _ = main.update(cx, |main, cx| main.delete_camera(&id, window, cx));
                true
            },
        ))
    });
}
