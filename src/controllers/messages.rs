use crate::views::main_window::MainWindow;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::notification::Notification;
use gpui_kit::{Context, Window};

impl MainWindow {
    pub fn show_error(&self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        tracing::error!("{text}");
        window.push_notification(Notification::error(text), cx);
    }

    pub fn show_success(&self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        tracing::info!("{text}");
        window.push_notification(Notification::success(text), cx);
    }
}
