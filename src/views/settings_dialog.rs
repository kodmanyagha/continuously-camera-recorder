use super::dialog_buttons::dialog_buttons;
use super::settings_form::SettingsForm;
use crate::language::t;
use crate::views::main_window::MainWindow;
use gpui_kit::component::WindowExt as _;
use gpui_kit::*;
use std::rc::Rc;

pub fn open(main: &MainWindow, window: &mut Window, cx: &mut Context<MainWindow>) {
    let form = Rc::new(SettingsForm::new(&main.settings, window, cx));
    let main = cx.entity().downgrade();
    window.open_dialog(cx, move |dialog, _, cx| {
        let (form_to_save, main) = (form.clone(), main.clone());
        dialog
            .title(t("settings"))
            .w(px(560.))
            .child(form.clone().render(cx))
            .footer(dialog_buttons(t("save"), move |window, cx| save(&form_to_save, &main, window, cx)))
    });
}

fn save(form: &SettingsForm, main: &WeakEntity<MainWindow>, window: &mut Window, cx: &mut App) -> bool {
    main.update(cx, |main, cx| match form.read(&main.settings, cx) {
        Ok(new) => {
            main.apply_settings(new, window, cx);
            true
        }
        Err(e) => {
            *form.error.borrow_mut() = e.to_string();
            window.refresh();
            false
        }
    })
    .unwrap_or(true)
}
