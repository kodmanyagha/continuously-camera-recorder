use super::{camera_dialog, delete_dialog};
use crate::language::t;
use crate::models::CameraConfig;
use crate::views::main_window::MainWindow;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

impl MainWindow {
    pub fn render_camera_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .p_3()
            .gap_2()
            .border_b_1()
            .border_color(cx.theme().border)
            .when_some(self.settings.selected_camera(), |row, camera| {
                row.child(self.camera_select(camera, cx))
                    .child(edit_button(camera.clone(), cx))
                    .child(delete_button(camera.clone(), cx))
            })
            .child(div().flex_1())
            .child(add_button("add-camera", cx))
    }

    fn camera_select(&self, selected: &CameraConfig, cx: &mut Context<Self>) -> impl IntoElement {
        let main = cx.entity().downgrade();
        let (cameras, selected_id) = (self.settings.cameras.clone(), selected.id.clone());
        Button::new("camera-select")
            .outline()
            .label(selected.name.clone())
            .dropdown_caret(true)
            .dropdown_menu(move |menu, _, _| {
                cameras.iter().fold(menu, |menu, camera| add_camera(menu, camera, &selected_id, &main))
            })
    }
}

fn add_camera(
    menu: PopupMenu,
    camera: &CameraConfig,
    selected: &str,
    main: &WeakEntity<MainWindow>,
) -> PopupMenu {
    let (id, main) = (camera.id.clone(), main.clone());
    let item = PopupMenuItem::new(camera.name.clone()).checked(camera.id == selected).on_click(
        move |_, window, cx| {
            let _ = main.update(cx, |main, cx| main.select_camera(id.clone(), window, cx));
        },
    );
    menu.item(item)
}

pub fn add_button(id: &'static str, cx: &mut Context<MainWindow>) -> Button {
    Button::new(id)
        .outline()
        .label(t("add_camera"))
        .on_click(cx.listener(|_, _, window, cx| camera_dialog::open(None, window, cx)))
}

fn edit_button(camera: CameraConfig, cx: &mut Context<MainWindow>) -> Button {
    Button::new("edit-camera")
        .ghost()
        .label(t("edit"))
        .on_click(cx.listener(move |_, _, window, cx| camera_dialog::open(Some(camera.clone()), window, cx)))
}

fn delete_button(camera: CameraConfig, cx: &mut Context<MainWindow>) -> Button {
    Button::new("delete-camera")
        .ghost()
        .label(t("delete"))
        .on_click(cx.listener(move |_, _, window, cx| delete_dialog::open(&camera, window, cx)))
}
