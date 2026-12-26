use gpui::{AnyElement, App, Window, div, prelude::*, px};
use ui_kit_gpui::chrome::{self, TitleBarState};
use ui_kit_gpui::glyph;
use ui_kit_gpui::select::select_button;
use ui_kit_gpui::settings_page;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{icon_button, tip};

use crate::Section;
use crate::page::{PAGE_PAD, block, caption, page};

pub const NAV_TEXT_X: f32 = space::MENU_MARGIN + 4.0 + space::BUTTON_PAD_X;
const ACTION_GAP: f32 = 4.0;

pub fn classic() -> bool {
    std::env::var("SHOWCASE_TITLE").is_ok_and(|v| v.eq_ignore_ascii_case("classic"))
}

pub fn sidebar_header(state: &TitleBarState, cx: &App) -> AnyElement {
    chrome::top_row("sidebar-header", state)
        .pl(px(chrome::leading_inset().max(NAV_TEXT_X)))
        .child(chrome::app_mark(glyph::CHART_LINE, "UI kit", cx))
        .into_any_element()
}

pub fn content_row(section: Section, state: &TitleBarState, window: &Window) -> AnyElement {
    let actions = page_actions(section);
    chrome::top_row("content-top", state)
        .pl(px(PAGE_PAD))
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .child(chrome::breadcrumb(&[section.group(), section.name()])),
        )
        .when(!actions.is_empty(), |row| {
            row.child(
                div()
                    .id("page-actions")
                    .occlude()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(ACTION_GAP))
                    .mx(px(chrome::TITLE_INSET))
                    .children(actions),
            )
        })
        .child(chrome::window_controls(window, palette().canvas))
        .into_any_element()
}

fn page_actions(section: Section) -> Vec<AnyElement> {
    if section != Section::TitleBar {
        return Vec::new();
    }
    [
        ("action-export", glyph::EXPORT, "Example action: export"),
        ("action-delete", glyph::TRASH, "Example action: delete"),
    ]
    .into_iter()
    .map(|(id, mark, name)| {
        icon_button(id, mark, None, true)
            .hoverable_tooltip(tip(name))
            .into_any_element()
    })
    .collect()
}

fn tall_example(state: &TitleBarState) -> AnyElement {
    let p = palette();
    let name = if chrome::tall_lights().is_some() {
        "The window buttons sit centred in this height"
    } else {
        "The window buttons keep the top of this height"
    };
    chrome::tall_row("tall-example", state)
        .w_full()
        .px(px(PAGE_PAD))
        .bg(p.sidebar)
        .border_1()
        .border_color(p.line)
        .child(chrome::breadcrumb(&["Project", name]))
        .into_any_element()
}

fn settings_example() -> AnyElement {
    let line = |first: bool, title: &'static str, note: &'static str| {
        settings_page::row(first)
            .child(settings_page::row_title(title))
            .child(div().flex_1())
            .child(settings_page::small_dim(note))
    };
    settings_page::section("Section title", None)
        .w_full()
        .child(
            settings_page::card()
                .child(line(true, "First row", "A note"))
                .child(line(false, "Second row", "Another note"))
                .child(settings_page::setting_row(
                    false,
                    "A setting",
                    Some("Its subject".into()),
                    settings_page::small_dim(
                        "What the chosen value does, on as many lines as it needs.",
                    ),
                    select_button("setting-example", "Value", None, true),
                )),
        )
        .into_any_element()
}

pub fn title_bar_page(state: &TitleBarState) -> AnyElement {
    page(
        "Title bar",
        "Seamless chrome: the sidebar runs to the top edge and the content column owns its top row.",
    )
    .child(block(
        "Anatomy",
        Some("chrome::top_row, app_mark, breadcrumb and window_controls"),
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(caption("Sidebar: chrome::app_mark (accent glyph, strong name) in a top_row on sidebar."))
            .child(caption("Content: chrome::breadcrumb, the page's icon buttons, then chrome::window_controls."))
            .child(caption("Drag anywhere on either top row to move the window; double-click toggles maximize."))
            .child(caption("Hover the window buttons: raised_hover, and danger for close, each with a tooltip."))
            .child(caption("SHOWCASE_TITLE=classic shows chrome::title_bar, the full-width sidebar-coloured bar, instead.")),
    ))
    .child(block(
        "Tall top row",
        Some("chrome::tall_row, TALL_TITLE and tall_lights"),
        tall_example(state),
    ))
    .child(block(
        "Settings card",
        Some("settings_page::section, card, row, row_title, small_dim and setting_row"),
        settings_example(),
    ))
    .into_any_element()
}
