use gpui::{
    ClickEvent, Context, IntoElement, MouseButton, MouseDownEvent, SharedString, div, prelude::*,
};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::scrollbar::scrollbar;

use crate::item::{Item, Kind, Target};
use crate::launcher::{Entry, Launcher};
use crate::result_row::{ResultRow, RowStatus, result_row};

fn tag(entry: &Entry) -> &'static str {
    match entry {
        Entry::Create => "Command",
        Entry::Settings | Entry::Path | Entry::Env | Entry::Webcam => "Start",
        Entry::Audio(_) => "Bluetooth",
        Entry::Item { item, .. } => match item.target.kind() {
            Kind::App => "App",
            Kind::Url => "URL",
            Kind::Command => "Command",
            Kind::Suite => "",
            Kind::Status => "Status",
        },
    }
}

fn label(entry: &Entry) -> SharedString {
    match entry {
        Entry::Create => "Create command...".into(),
        Entry::Settings => "Start Settings".into(),
        Entry::Path => "Path".into(),
        Entry::Env => "Environment variables".into(),
        Entry::Webcam => "Webcam".into(),
        Entry::Audio(device) => device.name.clone().into(),
        Entry::Item { item, .. } => item.name.clone().into(),
    }
}

impl Launcher {
    pub fn result_list(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let mut rows = div()
            .id("results")
            .size_full()
            .flex()
            .flex_col()
            .py(gpui::px(crate::launcher_frame::LIST_PAD_Y))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(self.highlight_bar());
        let show_app_icons = self.store.read(cx).show_app_icons;
        let now = self.clock();
        for (i, entry) in self.results.iter().enumerate() {
            let user = matches!(entry, Entry::Item { user: true, .. });
            let row = result_row(
                ("result", i),
                ResultRow {
                    icon: match entry {
                        Entry::Create => crate::icons::Icon::Glyph(crate::icons::PLUS),
                        Entry::Settings => crate::icons::Icon::Glyph(crate::icons::GEAR),
                        Entry::Path => crate::icons::Icon::Glyph(ui_kit_gpui::glyph::FOLDER_OPEN),
                        Entry::Env => crate::icons::Icon::Glyph(ui_kit_gpui::glyph::LIST),
                        Entry::Webcam => crate::icons::Icon::Glyph(ui_kit_gpui::glyph::RECORD),
                        Entry::Audio(_) => {
                            crate::icons::Icon::Glyph(ui_kit_gpui::glyph::HEADPHONES)
                        }
                        Entry::Item { item, .. } => {
                            crate::icons::Icon::for_target(&item.target, show_app_icons)
                        }
                    },
                    name: label(entry),
                    tag: tag(entry).into(),
                    suite: match entry {
                        Entry::Item {
                            item:
                                Item {
                                    target: Target::SuiteApp { exe, .. },
                                    ..
                                },
                            ..
                        } => Some(exe.is_none()),
                        _ => None,
                    },
                    highlighted: i == self.selected,
                    status: match entry {
                        Entry::Item { item, .. } => self.status.row(item, now),
                        Entry::Audio(device) => Some(RowStatus::Text(
                            crate::launcher_audio::action(device).into(),
                            1.0,
                        )),
                        _ => None,
                    },
                },
                cx,
            )
            .on_click(cx.listener(move |l, _: &ClickEvent, window, cx| {
                l.selected = i;
                l.move_highlight(false);
                l.run_selected(window, cx);
            }))
            .when(user, |row| {
                row.on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |l, e: &MouseDownEvent, window, cx| {
                        l.open_row_menu(i, e.position, window, cx)
                    }),
                )
            });
            rows = rows.child(row.inspect_as(format!("row {}", label(entry))));
        }
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(rows)
            .child(scrollbar("results-bar", self.scroll.clone()))
    }
}
