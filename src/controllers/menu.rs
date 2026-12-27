use crate::actions::*;
use crate::app;
use crate::language::{self, Language};
use crate::models::CameraState;
use crate::views::main_window::MainWindow;
use crate::views::{about_dialog, camera_dialog, delete_dialog, menu_bar, settings_dialog, shortcuts_dialog};
use gpui_kit::component::{GlobalState, WindowExt as _};
use gpui_kit::{Action, App, Context, Window};

type Work = fn(&mut MainWindow, &mut Window, &mut Context<MainWindow>);

pub fn listen(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    on::<SaveRecording>(cx, MainWindow::save_clip);
    on::<OpenLastVideo>(cx, MainWindow::open_last_video);
    on::<OpenFolder>(cx, MainWindow::open_folder);
    on::<StartOrStop>(cx, MainWindow::start_or_stop);
    on::<CloseWindow>(cx, |_, window, _| window.remove_window());
    on::<FullScreen>(cx, |_, window, _| window.toggle_fullscreen());
    on::<UseTurkish>(cx, |main, window, cx| main.set_language(Language::Tr, window, cx));
    on::<UseEnglish>(cx, |main, window, cx| main.set_language(Language::En, window, cx));
    on_dialog::<AddCamera>(cx, |_, window, cx| camera_dialog::open(None, window, cx));
    on_dialog::<EditCamera>(cx, MainWindow::edit_selected_camera);
    on_dialog::<DeleteCamera>(cx, MainWindow::ask_delete_selected_camera);
    on_dialog::<OpenSettings>(cx, |main, window, cx| settings_dialog::open(main, window, cx));
    on_dialog::<ShowShortcuts>(cx, |_, window, cx| shortcuts_dialog::open(window, cx));
    on_dialog::<ShowAbout>(cx, |_, window, cx| about_dialog::open(window, cx));
}

fn on<A: Action>(cx: &mut App, work: Work) {
    cx.on_action(move |_: &A, cx| cx.defer(move |cx| app::with_main(cx, work)));
}

fn on_dialog<A: Action>(cx: &mut App, open: Work) {
    cx.on_action(move |_: &A, cx| {
        cx.defer(move |cx| {
            app::with_main(cx, |main, window, cx| {
                if !window.has_active_dialog(cx) {
                    open(main, window, cx);
                }
            })
        })
    });
}

impl MainWindow {
    pub fn use_language(&self, window: &mut Window, cx: &mut Context<Self>) {
        language::set(self.settings.language);
        GlobalState::global_mut(cx).set_app_menus(menu_bar::menus(&self.settings));
        self.menu_bar.update(cx, |menu_bar, cx| menu_bar.reload(cx));
        app::update_tray(cx);
        window.refresh();
    }

    fn set_language(&mut self, language: Language, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.language = language;
        self.save_settings(window, cx);
    }

    fn start_or_stop(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if self.state == CameraState::Stopped {
            self.start_camera(cx);
        } else {
            self.stop_camera(cx);
        }
    }

    fn edit_selected_camera(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(camera) = self.settings.selected_camera().cloned() {
            camera_dialog::open(Some(camera), window, cx);
        }
    }

    fn ask_delete_selected_camera(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(camera) = self.settings.selected_camera().cloned() {
            delete_dialog::open(&camera, window, cx);
        }
    }
}
