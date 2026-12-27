use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::InputState;
use gpui_kit::component::v_flex;
use gpui_kit::*;

pub fn small_text(text: impl Into<SharedString>, cx: &App) -> Div {
    div().text_xs().text_color(cx.theme().muted_foreground).child(text.into())
}

pub fn field(label: &'static str, content: impl IntoElement, cx: &App) -> Div {
    v_flex().gap_1().child(small_text(label, cx)).child(content)
}

pub fn text_box(value: String, window: &mut Window, cx: &mut App) -> Entity<InputState> {
    cx.new(|cx| InputState::new(window, cx).default_value(value))
}

pub fn error_text(error: &str, cx: &App) -> Option<Div> {
    let text = div().text_sm().text_color(cx.theme().danger).child(error.to_string());
    (!error.is_empty()).then_some(text)
}

pub fn choice(label: String, selected: bool, select: impl Fn() + 'static) -> Button {
    let button = Button::new(SharedString::from(label.clone())).label(label);
    let button = if selected { button.primary() } else { button.outline() };
    button.on_click(move |_, window, _| {
        select();
        window.refresh();
    })
}

pub fn time_text(seconds: u64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::time_text;

    #[test]
    fn shows_hours_only_when_needed() {
        assert_eq!(time_text(754), "12:34");
        assert_eq!(time_text(86400), "24:00:00");
    }
}
