use gpui::{AnyElement, App, Context, SharedString, Window, div, prelude::*};
use ui_kit_gpui::columns::empty_note;
use ui_kit_gpui::file_icons::file_icon;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::tabs::{Tab, TabStrip};
use ui_kit_gpui::theme::palette;

use super::changes::LeftMode;
use super::shell::Shell;
use super::tabs::{EditorTab, TabKey};

fn strip_tab(tab: &EditorTab, cx: &App) -> Tab {
    let path = tab.key.path();
    let name = path.rsplit('/').next().unwrap_or(path).to_string();
    let icon = file_icon(&name);
    let (key, detail, tooltip) = match &tab.key {
        TabKey::File(p) => (format!("file:{p}"), None, p.clone()),
        TabKey::Diff(k) => {
            let group = k.group.title();
            (
                format!("diff:{group}:{}", k.path),
                Some(SharedString::from(group)),
                format!("{} ({group})", k.path),
            )
        }
        TabKey::Step(f) => (
            format!("step:{}:{}", f.step, f.path),
            Some(SharedString::from(f.time.clone())),
            format!("{} (changed at {})", f.path, f.time),
        ),
    };
    Tab {
        key: key.into(),
        title: name.into(),
        detail,
        tooltip: tooltip.into(),
        preview: tab.preview,
        pinned: tab.pinned,
        dirty: tab.pane.as_ref().is_some_and(|p| p.read(cx).is_dirty(cx)),
        icon: Some(icon),
    }
}

impl Shell {
    pub fn editor_area(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if std::mem::take(&mut self.changes.tabs.focus_left) {
            self.focus_work(window, cx);
        }
        self.active_tab_pane(window, cx);
        let tabs = &self.changes.tabs;
        let list = tabs.list.iter().map(|t| strip_tab(t, cx)).collect();
        let this = cx.entity().downgrade();
        let on = |run: fn(&mut Shell, usize, &mut Window, &mut Context<Shell>)| {
            let this = this.clone();
            move |i: usize, window: &mut Window, cx: &mut App| {
                let _ = this.update(cx, |shell, cx| run(shell, i, window, cx));
            }
        };
        let menu_at = this.clone();
        let reorder = this.clone();
        let strip = TabStrip::new("editor-tabs", list, tabs.active, tabs.scroll.clone())
            .on_select(on(|s, i, _, cx| s.activate_tab(i, cx)))
            .on_close(on(|s, i, w, cx| s.close_tab_at(i, w, cx)))
            .on_unpin(on(|s, i, _, cx| s.pin_tab(i, false, cx)))
            .on_double_click(on(|s, i, _, cx| {
                if let Some(key) = s.changes.tabs.list.get(i).map(|t| t.key.clone()) {
                    s.keep_tab(&key, cx);
                }
            }))
            .on_reorder(move |from, to, _, cx| {
                let _ = reorder.update(cx, |shell, cx| shell.reorder_tab(from, to, cx));
            })
            .on_context_menu(move |i, at, window, cx| {
                let _ = menu_at.update(cx, |shell, cx| shell.open_tab_menu(i, at, window, cx));
            });
        let pane = tabs.active_tab().and_then(|t| t.pane.clone());
        let body = match pane {
            Some(pane) => pane.into_any_element(),
            None if tabs.list.is_empty() => empty_note(match self.changes.mode {
                LeftMode::History => {
                    "Open a step on the left and choose a file to see what changed."
                }
                _ => "Open a file from the tree on the left.",
            })
            .into_any_element(),
            None => div().into_any_element(),
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_none()
                    .w_full()
                    .border_b_1()
                    .border_color(palette().line)
                    .child(strip),
            )
            .child(div().flex_1().min_h_0().min_w_0().child(body))
            .inspect_as("editor")
            .into_any_element()
    }
}
