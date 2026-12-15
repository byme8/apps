use gpui::{ClickEvent, Context, Div, Rgba, Window, div, prelude::*, px};

use super::marked_list::marked_list;
use super::{InspectorUi, separator, small};
use crate::app::{Action, DiskView};
use crate::ops::{format_count, format_size};
use crate::state::{AppState, METER_TIME};
use crate::theme::{self, space, text};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::Tween;
use ui_kit_gpui::widgets::{self, labelled};

pub(super) fn body(
    s: &AppState,
    ui: &mut InspectorUi,
    now: f64,
    window: &mut Window,
    cx: &mut Context<DiskView>,
) -> Div {
    let tree = s.tree.as_ref().expect("inspector needs a tree");
    let id = s.target();
    let node = tree.get(id);
    let busy = s.busy();
    let path = tree.path(id).display().to_string();
    let is_marked = s.marked.contains(&id);
    let name = if node.parent.is_none() {
        path.clone()
    } else {
        node.name.clone()
    };

    let mut col = div()
        .flex()
        .flex_col()
        .gap(px(space::ITEM_Y))
        .child(
            div()
                .text_size(px(text::HEADING))
                .font_weight(theme::STRONG)
                .text_color(theme::palette().text_strong)
                .child(name)
                .inspect_as("inspector name"),
        )
        .child(small(path, theme::palette().text_dim).inspect_as("inspector path"))
        .child(
            widgets::big_value(&format_size(node.size), 40.0, 18.0)
                .mt(px(12.0))
                .inspect_as("inspector big value"),
        )
        .child(
            small(
                format!("{} bytes", format_count(node.size)),
                theme::palette().text_dim,
            )
            .inspect_as("inspector bytes"),
        );

    if let Some(p) = node.parent {
        let hue = if is_marked {
            theme::palette().danger
        } else {
            theme::palette().accent
        };
        let parent = tree.get(p);
        let parent_name = if parent.parent.is_none() {
            tree.root_path.display().to_string()
        } else {
            parent.name.clone()
        };
        let mut shares = div().flex().flex_col().mt(px(12.0));
        let rows = [
            Some((format!("of {parent_name}"), parent.size)),
            (p != tree.root)
                .then(|| ("of everything scanned".to_owned(), tree.get(tree.root).size)),
        ];
        for (slot, row) in rows.into_iter().enumerate() {
            let Some((label, whole)) = row else { continue };
            if whole == 0 {
                continue;
            }
            let frac = node.size as f64 / whole as f64;
            let tween = ui.share[slot].get_or_insert_with(|| Tween::new(frac, METER_TIME));
            tween.set(frac, now);
            if tween.moving(now) {
                window.request_animation_frame();
            }
            shares = shares.child(share_row(label, frac, tween.value(now) as f32, hue));
        }
        col = col.child(shares.inspect_as("inspector shares"));
    }

    let mut facts: Vec<(&str, String)> = Vec::new();
    if node.is_dir {
        facts.push(("Files", format_count(node.files)));
        facts.push(("Folders", format_count(node.dirs)));
    }
    if let Some(m) = node.modified {
        let dt: chrono::DateTime<chrono::Local> = m.into();
        facts.push(("Modified", dt.format("%Y-%m-%d %H:%M").to_string()));
    }
    if !facts.is_empty() {
        let fact_col = |cells: Vec<Div>| div().flex().flex_col().gap(px(4.0)).children(cells);
        let cell = |s: String, color: Rgba| {
            div()
                .h(px(18.0))
                .flex()
                .items_center()
                .text_color(color)
                .child(s)
        };
        col = col.child(
            div()
                .flex()
                .gap(px(18.0))
                .child(fact_col(
                    facts
                        .iter()
                        .map(|(k, _)| cell((*k).to_owned(), theme::palette().text_dim))
                        .collect(),
                ))
                .child(fact_col(
                    facts
                        .into_iter()
                        .map(|(_, v)| cell(v, theme::palette().text))
                        .collect(),
                ))
                .inspect_as("inspector details"),
        );
    }
    if node.error {
        col = col.child(
            div()
                .text_color(theme::palette().danger_text)
                .child("Part of this folder could not be read, so it may be larger.")
                .inspect_as("inspector unreadable"),
        );
    }

    if node.parent.is_some() {
        let mark = if is_marked {
            "Unmark"
        } else {
            "Mark for removal"
        };
        let mark_button = widgets::shortcut_button("inspector-mark", mark, "Space", true)
            .aria_keyshortcuts("Space")
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.dispatch(Action::ToggleMark(id), cx)
            }));
        let mut bin =
            widgets::shortcut_button("inspector-bin", "Move to Recycle Bin…", "Del", !busy)
                .aria_keyshortcuts("Delete");
        if !busy {
            bin = bin.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.dispatch(Action::Delete(vec![id], false), cx)
            }));
        }
        col = col.child(
            div()
                .flex()
                .flex_col()
                .gap(px(space::ITEM_Y))
                .mt(px(12.0))
                .child(labelled(mark_button, mark))
                .child(labelled(bin, "Move to Recycle Bin…"))
                .inspect_as("inspector actions"),
        );
    }

    let open = widgets::quiet_button("inspector-open", "Open", true).on_click(
        cx.listener(move |this, _: &ClickEvent, _, cx| this.dispatch(Action::Open(id), cx)),
    );
    let reveal = widgets::quiet_button("inspector-reveal", "Show in Explorer", true).on_click(
        cx.listener(move |this, _: &ClickEvent, _, cx| this.dispatch(Action::Reveal(id), cx)),
    );
    let mut quiet = div()
        .flex()
        .flex_wrap()
        .gap_x(px(space::ITEM_X))
        .child(labelled(open, "Open"))
        .child(labelled(reveal, "Show in Explorer"));
    if node.is_dir {
        let mut rescan = widgets::quiet_button("inspector-rescan", "Rescan", !busy);
        if !busy {
            rescan = rescan.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.dispatch(Action::Rescan(id), cx)
            }));
        }
        quiet = quiet.child(labelled(rescan, "Rescan"));
    }
    col.child(quiet.inspect_as("inspector links"))
        .child(separator().mt(px(8.0)))
        .child(marked_list(s, busy, cx).inspect_as("marked list"))
}

fn share_row(label: String, frac: f64, level: f32, hue: Rgba) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(space::ITEM_Y))
        .mb(px(12.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(space::ITEM_X))
                .h(px(20.0))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(theme::palette().text_dim)
                        .child(label),
                )
                .child(div().flex_none().child(format!("{:.1}%", frac * 100.0))),
        )
        .child(widgets::meter(level, hue))
}
