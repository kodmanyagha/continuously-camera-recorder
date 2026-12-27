use crate::language::t;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::h_flex;
use gpui_kit::*;

pub fn dialog_buttons(
    label: String,
    ok: impl Fn(&mut Window, &mut App) -> bool + 'static,
) -> impl IntoElement {
    let cancel =
        Button::new("cancel").outline().label(t("cancel")).on_click(|_, window, cx| window.close_dialog(cx));
    let ok = Button::new("ok").primary().label(label).on_click(move |_, window, cx| {
        if ok(window, cx) {
            window.close_dialog(cx);
        }
    });
    h_flex().gap_2().justify_end().child(cancel).child(ok)
}
