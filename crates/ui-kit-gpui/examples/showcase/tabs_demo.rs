use gpui::{AnyElement, Context, ScrollHandle, Window, div, prelude::*, px};
use ui_kit_gpui::tabs::{Tab, TabStrip};
use ui_kit_gpui::theme::palette;

use crate::Showcase;
use crate::page::page;

pub struct Demo {
    tabs: Vec<Tab>,
    active: Option<usize>,
    scroll: ScrollHandle,
    last: String,
}

fn tab(path: &str, detail: Option<&str>, preview: bool, pinned: bool, dirty: bool) -> Tab {
    let title = path.rsplit('/').next().unwrap_or(path).to_string();
    Tab {
        key: path.to_string().into(),
        title: title.into(),
        detail: detail.map(|d| d.to_string().into()),
        tooltip: path.to_string().into(),
        preview,
        pinned,
        dirty,
        icon: None,
    }
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            tabs: vec![
                tab("Cargo.toml", None, false, true, false),
                tab("src/main.rs", None, false, false, false),
                tab("src/views/mod.rs", Some("views"), false, false, true),
                tab("src/model/mod.rs", Some("model"), true, false, false),
                tab(
                    "src/a_rather_long_file_name_for_the_compare_view_layout.rs",
                    None,
                    false,
                    false,
                    false,
                ),
                tab("README.md", None, false, false, false),
            ],
            active: Some(1),
            scroll: ScrollHandle::new(),
            last: "Click, double-click, middle-click or right-click a tab, or drag it to reorder"
                .into(),
        }
    }
}

impl Demo {
    fn select(&mut self, i: usize) {
        self.active = Some(i);
        self.scroll.scroll_to_item(i);
    }

    fn close(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        let closed = self.tabs.remove(i);
        self.last = format!("Closed {}", closed.title);
        self.active = match self.active {
            _ if self.tabs.is_empty() => None,
            Some(a) if a > i || a == self.tabs.len() => Some(a - 1),
            a => a,
        };
    }

    fn unpin(&mut self, i: usize) {
        let mut t = self.tabs.remove(i);
        t.pinned = false;
        let at = self.tabs.iter().take_while(|t| t.pinned).count();
        self.last = format!("Unpinned {}", t.title);
        self.tabs.insert(at, t);
        self.active = Some(at);
    }

    fn reorder(&mut self, from: usize, to: usize) {
        if from >= self.tabs.len() || to >= self.tabs.len() {
            return;
        }
        let active_key = self
            .active
            .and_then(|a| self.tabs.get(a))
            .map(|t| t.key.clone());
        let t = self.tabs.remove(from);
        self.last = format!("Moved {} from {from} to {to}", t.title);
        self.tabs.insert(to, t);
        self.active = active_key.and_then(|k| self.tabs.iter().position(|t| t.key == k));
    }
}

pub fn page_view(s: &mut Showcase, _: &mut Window, cx: &mut Context<Showcase>) -> AnyElement {
    let p = palette();
    let d = &s.tabs;
    let entity = cx.entity();
    let (e1, e2, e3, e4, e5, e6) = (
        entity.clone(),
        entity.clone(),
        entity.clone(),
        entity.clone(),
        entity.clone(),
        entity,
    );
    let strip = TabStrip::new("tabs-demo", d.tabs.clone(), d.active, d.scroll.clone())
        .on_select(move |i, _, cx| {
            e1.update(cx, |s, cx| {
                s.tabs.select(i);
                s.tabs.last = format!("Selected {}", s.tabs.tabs[i].title);
                cx.notify();
            })
        })
        .on_close(move |i, _, cx| {
            e2.update(cx, |s, cx| {
                s.tabs.close(i);
                cx.notify();
            })
        })
        .on_unpin(move |i, _, cx| {
            e3.update(cx, |s, cx| {
                s.tabs.unpin(i);
                cx.notify();
            })
        })
        .on_double_click(move |i, _, cx| {
            e4.update(cx, |s, cx| {
                s.tabs.tabs[i].preview = false;
                s.tabs.last = format!("Kept {}", s.tabs.tabs[i].title);
                cx.notify();
            })
        })
        .on_context_menu(move |i, at, _, cx| {
            e5.update(cx, |s, cx| {
                s.tabs.last = format!(
                    "Menu for {} at {:.0}, {:.0}",
                    s.tabs.tabs[i].title,
                    f32::from(at.x),
                    f32::from(at.y)
                );
                cx.notify();
            })
        })
        .on_reorder(move |from, to, _, cx| {
            e6.update(cx, |s, cx| {
                s.tabs.reorder(from, to);
                cx.notify();
            })
        });
    let body = d
        .active
        .and_then(|i| d.tabs.get(i))
        .map_or("No open file".to_string(), |t| t.tooltip.to_string());
    page(
        "Tab strip",
        "Editor tabs: the active tab is a raised pill on the caller's surface. Italic is a preview tab, the pin glyph unpins, the dot marks unsaved edits.",
    )
    .child(div().text_color(p.text_dim).child(d.last.clone()))
    .child(
        div()
            .flex()
            .flex_col()
            .w(px(720.0))
            .h(px(240.0))
            .border_1()
            .border_color(p.line)
            .child(strip)
            .child(div().flex_1().bg(p.canvas).p(px(12.0)).text_color(p.text).child(body)),
    )
    .into_any_element()
}
