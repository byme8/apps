pub mod categorical;
pub mod chrome;
pub mod columns;
pub mod dialog;
pub mod dialog_focus;
pub mod focus;
pub mod glyph;
pub mod graph;
mod graph_paint;
pub mod icons;
pub mod inspect;
pub mod menu;
mod menu_nav;
pub mod motion;
pub mod number_field;
pub mod path_fit;
pub mod rail;
pub mod scrollbar;
mod scrollbar_paint;
pub mod selection;
pub mod stacked;
mod stacked_paint;
pub mod table;
mod table_resize;
mod table_section;
pub mod text_field;
mod text_field_history;
mod text_field_menu;
pub mod text_field_word;
pub mod theme;
pub mod widgets;

pub fn bind_keys(cx: &mut gpui::App) {
    text_field::bind_keys(cx);
    menu::bind_keys(cx);
    selection::bind_keys(cx);
    focus::bind_keys(cx);
    dialog_focus::bind_keys(cx);
}
