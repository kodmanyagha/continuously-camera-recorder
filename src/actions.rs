use gpui_kit::{App, KeyBinding, actions};

actions!(
    recorder,
    [
        SaveRecording, OpenLastVideo, OpenFolder, StartOrStop, CloseWindow, Quit, AddCamera, EditCamera,
        DeleteCamera, OpenSettings, FullScreen, UseTurkish, UseEnglish, ShowShortcuts, ShowAbout,
    ]
);

pub fn add_shortcuts(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-s", SaveRecording, None),
        KeyBinding::new("ctrl-l", OpenLastVideo, None),
        KeyBinding::new("ctrl-o", OpenFolder, None),
        KeyBinding::new("ctrl-r", StartOrStop, None),
        KeyBinding::new("ctrl-w", CloseWindow, None),
        KeyBinding::new("ctrl-q", Quit, None),
        KeyBinding::new("ctrl-n", AddCamera, None),
        KeyBinding::new("ctrl-e", EditCamera, None),
        KeyBinding::new("ctrl-,", OpenSettings, None),
        KeyBinding::new("f11", FullScreen, None),
    ]);
}
