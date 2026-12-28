pub mod appearance_store;
pub mod categorical;
pub mod chip;
pub mod chrome;
mod chrome_breadcrumb;
mod chrome_buttons;
mod chrome_tall;
pub mod code_excerpt;
pub mod columns;
pub mod commit_graph;
mod commit_graph_paint;
mod commit_graph_rows;
mod copied_line;
pub mod copy_button;
pub mod dialog;
pub mod dialog_focus;
mod dialog_footer;
pub mod diff_view;
mod diff_view_edit;
mod diff_view_edit_bind;
mod diff_view_edit_input;
mod diff_view_edit_keys;
mod diff_view_goto;
mod diff_view_inline;
mod diff_view_model;
mod diff_view_nav;
mod diff_view_overview;
mod diff_view_render;
mod diff_view_row;
mod diff_view_select;
mod diff_view_select_mouse;
mod diff_view_wrap;
pub mod dither;
pub mod dither_controls;
pub mod dither_meter;
pub mod dither_reveal;
pub mod dither_wave;
pub mod double_tap;
pub mod drag;
pub mod elevation;
pub mod expander;
#[cfg(feature = "file-icons")]
pub mod file_icons;
pub mod filter_list;
mod filter_list_view;
pub mod focus;
pub mod frame;
pub mod glyph;
pub mod graph;
mod graph_paint;
#[cfg(feature = "highlight")]
pub mod highlight;
pub mod icons;
pub mod inspect;
#[cfg(feature = "markdown")]
pub mod markdown;
#[cfg(feature = "markdown")]
mod markdown_code;
#[cfg(feature = "markdown")]
mod markdown_copy;
#[cfg(feature = "markdown")]
mod markdown_inline;
#[cfg(feature = "markdown")]
pub mod markdown_select;
#[cfg(feature = "markdown")]
mod markdown_select_flat;
#[cfg(feature = "markdown")]
mod markdown_select_frame;
#[cfg(feature = "markdown")]
mod markdown_select_keys;
#[cfg(feature = "markdown")]
mod markdown_select_mouse;
#[cfg(feature = "markdown")]
mod markdown_select_rows;
#[cfg(feature = "markdown")]
mod markdown_tones;
#[cfg(feature = "markdown")]
pub mod markdown_view;
#[cfg(feature = "markdown")]
mod markdown_view_blocks;
#[cfg(feature = "markdown")]
mod markdown_view_code;
#[cfg(feature = "markdown")]
mod markdown_view_table;
pub mod menu;
mod menu_nav;
mod menu_parts;
pub mod motion;
pub mod number_field;
pub mod path_fit;
pub mod rail;
pub mod scrollbar;
mod scrollbar_paint;
pub mod search_panel;
mod search_panel_view;
mod segmented;
pub mod select;
pub mod selection;
mod selection_glide;
pub mod settings_appearance;
pub mod settings_nav;
pub mod settings_page;
pub mod skeleton;
pub mod snapshot;
#[cfg(feature = "snapshot-harness")]
pub mod snapshot_harness;
pub mod spinner;
pub mod split;
pub mod stacked;
mod stacked_paint;
pub mod status_cell;
pub mod suite;
pub mod syntax;
mod syntax_override;
pub mod syntax_report;
#[cfg(feature = "syntax-file")]
pub mod syntax_store;
pub mod table;
mod table_disclosure;
mod table_header;
mod table_parts;
mod table_resize;
mod table_section;
mod table_type_ahead;
pub mod tabs;
mod tabs_drag;
mod tabs_item;
pub mod text_field;
pub mod text_field_area;
mod text_field_edit;
mod text_field_element;
mod text_field_history;
mod text_field_input;
mod text_field_look;
mod text_field_menu;
pub mod text_field_multiline;
pub mod text_field_nav;
mod text_field_rows;
pub mod text_field_word;
pub mod theme;
mod theme_color;
mod theme_mode;
mod tip_above;
mod tip_text;
pub mod widgets;
mod widgets_meter;
mod widgets_round;

pub use app_base::{app_dirs, login_env};

pub fn bind_keys(cx: &mut gpui::App) {
    text_field::bind_keys(cx);
    menu::bind_keys(cx);
    selection::bind_keys(cx);
    filter_list::bind_keys(cx);
    search_panel::bind_keys(cx);
    focus::bind_keys(cx);
    dialog_focus::bind_keys(cx);
    tip_text::bind_keys(cx);
    #[cfg(feature = "markdown")]
    markdown_select::bind_keys(cx);
    diff_view_select::bind_keys(cx);
    diff_view_edit_bind::bind_edit_keys(cx);
}
