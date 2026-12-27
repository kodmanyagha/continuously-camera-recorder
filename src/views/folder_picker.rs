use crate::language::t;
use gpui_kit::component::button::Button;
use gpui_kit::component::h_flex;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::*;

pub fn folder_picker(folder: &Entity<InputState>) -> impl IntoElement {
    let input = folder.clone();
    let button = Button::new("pick-folder")
        .outline()
        .label(t("choose"))
        .on_click(move |_, window, cx| pick(input.clone(), window, cx));
    h_flex().gap_2().child(div().flex_1().child(Input::new(folder))).child(button)
}

fn pick(input: Entity<InputState>, window: &mut Window, cx: &mut App) {
    let answer = cx.prompt_for_paths(PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some(t("choose_folder").into()),
    });
    window
        .spawn(cx, async move |cx| {
            let Ok(Ok(Some(folders))) = answer.await else {
                return;
            };
            let Some(folder) = folders.first() else {
                return;
            };
            let text = folder.display().to_string();
            let _ = cx.update(|window, cx| {
                input.update(cx, |input, cx| input.set_value(text, window, cx));
            });
        })
        .detach();
}
