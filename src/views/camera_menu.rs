use crate::language::t;
use crate::models::CameraKind;
use crate::services::local_cameras;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::*;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
pub struct Source {
    pub kind: CameraKind,
    pub name: String,
    pub device: PathBuf,
}

pub type Selected = Rc<RefCell<Option<Source>>>;

impl Source {
    pub fn droidcam(kind: CameraKind) -> Self {
        let name =
            if kind == CameraKind::Wifi { "iPhone (DroidCam, Wi-Fi)" } else { "iPhone (DroidCam, USB)" };
        Self { kind, name: name.into(), device: PathBuf::new() }
    }
}

pub fn camera_menu(selected: &Selected) -> impl IntoElement {
    let label = match &*selected.borrow() {
        Some(source) => source.name.clone(),
        None => t("choose_camera"),
    };
    let selected = selected.clone();
    Button::new("camera-source").outline().label(label).dropdown_caret(true).dropdown_menu(
        move |menu, _, _| {
            all_sources().into_iter().fold(menu, |menu, source| add_source(menu, source, &selected))
        },
    )
}

fn all_sources() -> Vec<Source> {
    let mut sources = vec![Source::droidcam(CameraKind::Usb), Source::droidcam(CameraKind::Wifi)];
    let local = local_cameras::list().into_iter();
    sources.extend(local.map(|camera| Source {
        kind: CameraKind::Local,
        name: camera.name,
        device: camera.path,
    }));
    sources
}

fn add_source(menu: PopupMenu, source: Source, selected: &Selected) -> PopupMenu {
    let checked = selected.borrow().as_ref() == Some(&source);
    let selected = selected.clone();
    let item = PopupMenuItem::new(source.name.clone()).checked(checked).on_click(move |_, window, _| {
        *selected.borrow_mut() = Some(source.clone());
        window.refresh();
    });
    menu.item(item)
}
