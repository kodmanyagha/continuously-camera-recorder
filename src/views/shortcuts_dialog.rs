use crate::language::t;
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::{GlobalState, WindowExt as _, h_flex, v_flex};
use gpui_kit::*;

pub fn open(window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, |dialog, window, cx| {
        let rows = GlobalState::global(cx)
            .app_menus()
            .iter()
            .flat_map(|menu| &menu.items)
            .filter_map(|item| shortcut_row(item, window));
        dialog.title(t("shortcuts")).w(px(440.)).child(v_flex().gap_2().pb_2().children(rows))
    });
}

fn shortcut_row(item: &OwnedMenuItem, window: &Window) -> Option<Div> {
    let OwnedMenuItem::Action { name, action, .. } = item else {
        return None;
    };
    let keys = Kbd::binding_for_action(action.as_ref(), None, window)?;
    Some(h_flex().justify_between().text_sm().child(name.to_string()).child(keys))
}
