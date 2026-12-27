use super::menu_bar;
use crate::language;
use crate::models::{CameraState, Settings};
use crate::services;
use crate::services::camera::Camera;
use gpui_kit::component::menu::AppMenuBar;
use gpui_kit::component::{ActiveTheme as _, GlobalState, TitleBar, v_flex, window_border};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::sync::Arc;

pub struct MainWindow {
    pub settings: Settings,
    pub camera: Option<Camera>,
    pub old_preview: Option<Camera>,
    pub state: CameraState,
    pub picture: Option<Arc<RenderImage>>,
    pub ready_seconds: u64,
    pub saving: bool,
    pub menu_bar: Entity<AppMenuBar>,
    focus: FocusHandle,
    camera_watcher: Task<()>,
    _time_watcher: Task<()>,
}

impl MainWindow {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let settings = services::settings::load().unwrap_or_else(|e| {
            tracing::warn!("ayarlar okunamadı, varsayılanlar kullanılıyor: {e:#}");
            Settings::default()
        });
        language::set(settings.language);
        GlobalState::global_mut(cx).set_app_menus(menu_bar::menus(&settings));
        let menu_bar = AppMenuBar::new(cx);
        let mut this = Self {
            settings,
            camera: None,
            old_preview: None,
            state: CameraState::Connecting,
            picture: None,
            ready_seconds: 0,
            saving: false,
            menu_bar,
            focus: cx.focus_handle(),
            camera_watcher: Task::ready(()),
            _time_watcher: Self::watch_ready_time(cx),
        };
        this.start_camera(cx);
        this
    }

    pub fn on_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.set_window_title("Continuously Camera Recorder");
        self.camera_watcher = Self::watch_camera(window, cx);
        self.focus.focus(window, cx);
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let own_title_bar = matches!(window.window_decorations(), Decorations::Client { .. });
        let content = v_flex()
            .track_focus(&self.focus)
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .when(own_title_bar, |this| {
                this.child(TitleBar::new().child(div().text_sm().child("Continuously Camera Recorder")))
            })
            .child(self.render_menu_bar(cx))
            .child(self.render_camera_bar(cx))
            .child(self.render_picture(cx))
            .child(self.render_bottom_bar(cx));
        window_border().shadow_size(px(0.)).child(content)
    }
}
