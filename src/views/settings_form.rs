use super::folder_picker::folder_picker;
use super::ui::{choice, error_text, field, text_box};
use crate::models::{Settings, VideoFormat};
use anyhow::{Result, ensure};
use gpui_kit::component::input::InputState;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

pub struct SettingsForm {
    format: Cell<VideoFormat>,
    folder: Entity<InputState>,
    show_time: Cell<bool>,
    pub error: RefCell<String>,
}

impl SettingsForm {
    pub fn new(old: &Settings, window: &mut Window, cx: &mut App) -> Self {
        Self {
            format: Cell::new(old.format),
            folder: text_box(old.folder.display().to_string(), window, cx),
            show_time: Cell::new(old.show_time),
            error: RefCell::default(),
        }
    }

    pub fn read(&self, old: &Settings, cx: &App) -> Result<Settings> {
        let folder = PathBuf::from(self.folder.read(cx).value().trim());
        ensure!(folder.is_absolute(), "Kayıt klasörü / ile başlayan tam yol olmalı");
        Ok(Settings { format: self.format.get(), folder, show_time: self.show_time.get(), ..old.clone() })
    }

    pub fn render(self: Rc<Self>, cx: &App) -> impl IntoElement {
        v_flex()
            .gap_3()
            .child(field("Dosya formatı", self.format_buttons(), cx))
            .child(field("Kayıt klasörü", folder_picker(&self.folder), cx))
            .child(field("Videoda tarih ve saat", self.time_buttons(), cx))
            .children(error_text(&self.error.borrow(), cx))
    }

    fn time_buttons(self: &Rc<Self>) -> Div {
        h_flex().gap_2().children([("Göster", true), ("Gösterme", false)].map(|(label, show)| {
            let form = self.clone();
            choice(label.into(), self.show_time.get() == show, move || form.show_time.set(show))
        }))
    }

    fn format_buttons(self: &Rc<Self>) -> Div {
        h_flex().gap_2().children(VideoFormat::CHOICES.map(|format| {
            let form = self.clone();
            let label = format.extension().to_uppercase();
            choice(label, self.format.get() == format, move || form.format.set(format))
        }))
    }
}
