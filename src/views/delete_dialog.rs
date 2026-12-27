use super::dialog_buttons::dialog_buttons;
use crate::models::CameraConfig;
use crate::views::main_window::MainWindow;
use gpui_kit::component::WindowExt as _;
use gpui_kit::*;

pub fn open(camera: &CameraConfig, window: &mut Window, cx: &mut Context<MainWindow>) {
    let (id, main) = (camera.id.clone(), cx.entity().downgrade());
    let title = format!("{} silinsin mi?", camera.name);
    window.open_dialog(cx, move |dialog, _, _| {
        let (id, main) = (id.clone(), main.clone());
        dialog
            .title(title.clone())
            .w(px(440.))
            .child(
                "Bu kameranın kalıcı yapılmamış son dakikaları da silinir. Kalıcı yaptığın videolar kalır.",
            )
            .footer(dialog_buttons("Sil", move |window, cx| {
                let _ = main.update(cx, |main, cx| main.delete_camera(&id, window, cx));
                true
            }))
    });
}
