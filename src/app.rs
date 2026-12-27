use crate::actions;
use crate::controllers::menu;
use crate::models::AppEvent;
use crate::services::tray::{self, AppTray};
use crate::views::main_window::MainWindow;
use async_channel::{Receiver, Sender};
use gpui_kit::component::{Theme, ThemeMode, TitleBar};
use gpui_kit::*;
use ksni::blocking::Handle;

struct AppState {
    main: Entity<MainWindow>,
    window: Option<AnyWindowHandle>,
    tray: Option<Handle<AppTray>>,
}

impl Global for AppState {}

pub fn run(events: Sender<AppEvent>, received: Receiver<AppEvent>, hidden: bool) {
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx| {
        gpui_kit::init(cx);
        Theme::change(ThemeMode::Dark, None, cx);
        let main = cx.new(MainWindow::new);
        let tray = tray::start(events, hidden);
        cx.set_quit_mode(if tray.is_some() { QuitMode::Explicit } else { QuitMode::LastWindowClosed });
        cx.set_global(AppState { main, window: None, tray });
        listen(received, cx);
        actions::add_shortcuts(cx);
        menu::listen(cx);
        if !hidden {
            show(cx);
        }
    });
}

fn listen(received: Receiver<AppEvent>, cx: &mut App) {
    cx.spawn(async move |cx| {
        while let Ok(event) = received.recv().await {
            cx.update(|cx| match event {
                AppEvent::Show => show(cx),
                AppEvent::Quit => cx.quit(),
            });
        }
    })
    .detach();
}

pub fn with_main(cx: &mut App, work: impl FnOnce(&mut MainWindow, &mut Window, &mut Context<MainWindow>)) {
    let state = cx.global::<AppState>();
    let (main, window) = (state.main.clone(), state.window);
    if let Some(window) = window {
        let _ = window.update(cx, |_, window, cx| main.update(cx, |main, cx| work(main, window, cx)));
    }
}

pub fn update_tray(cx: &App) {
    if let Some(tray) = &cx.global::<AppState>().tray {
        tray.update(|_| {});
    }
}

fn show(cx: &mut App) {
    let open = cx.global::<AppState>().window;
    let shown = open.is_some_and(|window| window.update(cx, |_, window, _| window.activate_window()).is_ok());
    if !shown {
        open_window(cx);
    }
    cx.activate(true);
}

fn open_window(cx: &mut App) {
    let main = cx.global::<AppState>().main.clone();
    let options = window_options(cx);
    let opened = gpui_kit::open_window(options, cx, |window, cx| {
        main.update(cx, |main, cx| main.on_open(window, cx));
        main
    });
    match opened {
        Ok((window, _)) => cx.global_mut::<AppState>().window = Some(window),
        Err(error) => tracing::error!("pencere açılamadı: {error:#}"),
    }
}

fn window_options(cx: &mut App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::centered(size(px(1040.), px(760.)), cx)),
        window_decorations: Some(WindowDecorations::Server),
        window_min_size: Some(size(px(760.), px(480.))),
        app_id: Some("continuously-camera-recorder".into()),
        ..TitleBar::window_options()
    }
}
