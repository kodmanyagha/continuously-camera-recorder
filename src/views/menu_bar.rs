use crate::actions::*;
use crate::language::{Language, t};
use crate::models::Settings;
use crate::views::main_window::MainWindow;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::*;

impl MainWindow {
    pub fn render_menu_bar(&self, cx: &App) -> impl IntoElement {
        let line = cx.theme().border;
        div().h(px(34.)).px_2().py_1().border_b_1().border_color(line).child(self.menu_bar.clone())
    }
}

pub fn menus(settings: &Settings) -> Vec<OwnedMenu> {
    let has_camera = settings.selected_camera().is_some();
    [file_menu(has_camera), edit_menu(has_camera), view_menu(settings.language), help_menu()]
        .into_iter()
        .map(Menu::owned)
        .collect()
}

fn file_menu(has_camera: bool) -> Menu {
    Menu::new(t("menu_file")).items([
        MenuItem::action(t("save_recording"), SaveRecording).disabled(!has_camera),
        MenuItem::action(t("open_last_video"), OpenLastVideo),
        MenuItem::action(t("open_folder"), OpenFolder),
        MenuItem::separator(),
        MenuItem::action(t("start_or_stop"), StartOrStop).disabled(!has_camera),
        MenuItem::separator(),
        MenuItem::action(t("close_window"), CloseWindow),
        MenuItem::action(t("quit"), Quit),
    ])
}

fn edit_menu(has_camera: bool) -> Menu {
    Menu::new(t("menu_edit")).items([
        MenuItem::action(t("add_camera"), AddCamera),
        MenuItem::action(t("edit_camera"), EditCamera).disabled(!has_camera),
        MenuItem::action(t("delete_camera"), DeleteCamera).disabled(!has_camera),
        MenuItem::separator(),
        MenuItem::action(t("settings"), OpenSettings),
    ])
}

fn view_menu(language: Language) -> Menu {
    let languages = Menu::new(t("language")).items([
        MenuItem::action(Language::Tr.name(), UseTurkish).checked(language == Language::Tr),
        MenuItem::action(Language::En.name(), UseEnglish).checked(language == Language::En),
    ]);
    Menu::new(t("menu_view"))
        .items([MenuItem::action(t("full_screen"), FullScreen), MenuItem::submenu(languages)])
}

fn help_menu() -> Menu {
    Menu::new(t("menu_help"))
        .items([MenuItem::action(t("shortcuts"), ShowShortcuts), MenuItem::action(t("about"), ShowAbout)])
}
