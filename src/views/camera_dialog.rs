use super::camera_form::CameraForm;
use super::dialog_buttons::dialog_buttons;
use crate::language::t;
use crate::models::CameraConfig;
use crate::views::main_window::MainWindow;
use gpui_kit::component::WindowExt as _;
use gpui_kit::*;
use std::rc::Rc;

pub fn open(camera: Option<CameraConfig>, window: &mut Window, cx: &mut Context<MainWindow>) {
    let title = if camera.is_some() { t("edit_camera") } else { t("add_camera") };
    let form = Rc::new(CameraForm::new(camera, window, cx));
    let main = cx.entity().downgrade();
    window.open_dialog(cx, move |dialog, _, cx| {
        let (form_to_save, main) = (form.clone(), main.clone());
        dialog
            .title(title.clone())
            .w(px(740.))
            .child(form.clone().render(cx))
            .footer(dialog_buttons(t("save"), move |window, cx| save(&form_to_save, &main, window, cx)))
    });
}

fn save(form: &CameraForm, main: &WeakEntity<MainWindow>, window: &mut Window, cx: &mut App) -> bool {
    let camera = form.read(cx);
    let preview = form.preview.update(cx, |preview, _| preview.take_camera());
    main.update(cx, |main, cx| {
        main.stop_preview(preview);
        let result = camera.and_then(|camera| main.add_or_update_camera(camera, window, cx));
        if let Err(e) = &result {
            *form.error.borrow_mut() = e.to_string();
            window.refresh();
        }
        result.is_ok()
    })
    .unwrap_or(true)
}
