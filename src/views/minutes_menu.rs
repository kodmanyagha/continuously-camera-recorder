use super::ui::small_text;
use crate::language::t_with;
use crate::models::keep_minutes::{CHOICES, label};
use crate::services::recorder::max_gigabytes;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::v_flex;
use gpui_kit::*;
use std::cell::Cell;
use std::rc::Rc;

pub fn minutes_menu(minutes: &Rc<Cell<u64>>, cx: &App) -> impl IntoElement {
    let selected = minutes.clone();
    let button = Button::new("minutes")
        .outline()
        .label(label(minutes.get()))
        .dropdown_caret(true)
        .dropdown_menu(move |menu, _, _| add_choices(menu, &selected));
    let space = t_with("disk_space", &[("size", &format!("{:.1}", max_gigabytes(minutes.get())))]);
    v_flex().gap_1().items_start().child(button).child(small_text(space, cx))
}

fn add_choices(menu: PopupMenu, selected: &Rc<Cell<u64>>) -> PopupMenu {
    CHOICES.into_iter().fold(menu, |menu, minutes| {
        let cell = selected.clone();
        let item = PopupMenuItem::new(label(minutes)).checked(cell.get() == minutes).on_click(
            move |_, window, _| {
                cell.set(minutes);
                window.refresh();
            },
        );
        menu.item(item)
    })
}
