use super::folder_picker::folder_picker;
use super::ui::{choice, error_text, field, text_box};
use crate::language::{Language, t};
use crate::models::{Settings, VideoFormat};
use anyhow::{Result, ensure};
use gpui_kit::component::input::InputState;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

pub struct SettingsForm {
    language: Cell<Language>,
    format: Cell<VideoFormat>,
    folder: Entity<InputState>,
    show_time: Cell<bool>,
    pub error: RefCell<String>,
}

impl SettingsForm {
    pub fn new(old: &Settings, window: &mut Window, cx: &mut App) -> Self {
        Self {
            language: Cell::new(old.language),
            format: Cell::new(old.format),
            folder: text_box(old.folder.display().to_string(), window, cx),
            show_time: Cell::new(old.show_time),
            error: RefCell::default(),
        }
    }

    pub fn read(&self, old: &Settings, cx: &App) -> Result<Settings> {
        let folder = PathBuf::from(self.folder.read(cx).value().trim());
        ensure!(folder.is_absolute(), t("folder_must_be_full_path"));
        Ok(Settings {
            language: self.language.get(),
            format: self.format.get(),
            folder,
            show_time: self.show_time.get(),
            ..old.clone()
        })
    }

    pub fn render(self: Rc<Self>, cx: &App) -> impl IntoElement {
        v_flex()
            .gap_3()
            .child(field(t("language"), self.language_buttons(), cx))
            .child(field(t("file_format"), self.format_buttons(), cx))
            .child(field(t("recording_folder"), folder_picker(&self.folder), cx))
            .child(field(t("time_on_video"), self.time_buttons(), cx))
            .children(error_text(&self.error.borrow(), cx))
    }

    fn language_buttons(self: &Rc<Self>) -> Div {
        h_flex().gap_2().children(Language::CHOICES.map(|language| {
            let form = self.clone();
            let selected = self.language.get() == language;
            choice(language.name().into(), selected, move || form.language.set(language))
        }))
    }

    fn time_buttons(self: &Rc<Self>) -> Div {
        h_flex().gap_2().children([(t("show"), true), (t("hide"), false)].map(|(label, show)| {
            let form = self.clone();
            choice(label, self.show_time.get() == show, move || form.show_time.set(show))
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
