use gpui::{AnyElement, Context, Window, div, list, prelude::*, px};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::split::split;
use ui_kit_gpui::theme::space;
use ui_kit_gpui::widgets::{quiet_button, tip};

use crate::git::compare::SIDE_LIMIT;
use crate::ui::format;
use crate::ui::view_row::{FILTER_MIN_WIDTH, FILTER_WIDTH};

use super::commit_rows::{clickable, commit_row, heading, note, scrolled};
use super::load::Slot;
use super::view::{CompareView, Focus};

pub(super) fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

impl CompareView {
    fn no_commits_note(&self, which: bool) -> String {
        let Some((a, b)) = self.short_refs() else {
            return String::new();
        };
        let (this, other) = if which { (b, a) } else { (a, b) };
        format!("{other} contains every commit of {this}.")
    }

    fn side(&self, which: bool, cx: &mut Context<Self>) -> AnyElement {
        let (a, b) = self.short_refs().unwrap_or_default();
        let (name, rows, state) = if which {
            (b, &self.b_rows, &self.b_list)
        } else {
            (a, &self.a_rows, &self.a_list)
        };
        let truncated = self.comparison.ready().is_some_and(|c| c.truncated);
        let label = if truncated {
            format!("Only in {name} (first {} shown)", format::count(SIDE_LIMIT))
        } else {
            format!("Only in {name} ({})", rows.len())
        };
        let list_id = if which { Focus::B } else { Focus::A };
        let body = match &self.comparison {
            Slot::Loading => note("Loading commits\u{2026}"),
            Slot::Failed(e) => note(format!("The commits could not be listed: {e}")),
            Slot::Ready(_) if rows.is_empty() => note(self.no_commits_note(which)),
            Slot::Ready(_) => list(
                state.clone(),
                cx.processor(
                    move |this: &mut CompareView, i: usize, _: &mut Window, cx| {
                        let rows = if which { &this.b_rows } else { &this.a_rows };
                        let Some(r) = rows.get(i) else {
                            return div().into_any_element();
                        };
                        let selected = this.inspected() == Some(r.commit.hash.as_str());
                        let mark = if selected { " selected" } else { "" };
                        let name = format!("commit row \"{}\"{mark}", r.commit.subject);
                        clickable(
                            commit_row(&r.commit, r.equivalent, selected),
                            list_id,
                            i,
                            cx,
                        )
                        .inspect_as(name)
                        .into_any_element()
                    },
                ),
            )
            .size_full()
            .into_any_element(),
        };
        let id = if which {
            "commits-b-bar"
        } else {
            "commits-a-bar"
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .child(heading(label, None))
            .child(scrolled(id, state, body))
            .inspect_as(if which { "commits b" } else { "commits a" })
            .into_any_element()
    }

    fn search_results(&self, cx: &mut Context<Self>) -> AnyElement {
        let label = match &self.search.results {
            Slot::Ready(found) => format!(
                "Commits that change \u{201c}{}\u{201d} ({})",
                self.search.query,
                found.len()
            ),
            _ => format!("Commits that change \u{201c}{}\u{201d}", self.search.query),
        };
        let body = match &self.search.results {
            Slot::Loading => note("Searching\u{2026}"),
            Slot::Failed(e) => note(format!("The search failed: {e}")),
            Slot::Ready(found) if found.is_empty() => {
                note("No commit in this comparison adds or removes that text.")
            }
            Slot::Ready(_) => list(
                self.search.list.clone(),
                cx.processor(|this: &mut CompareView, i: usize, _: &mut Window, cx| {
                    let Some(c) = this.search.results.ready().and_then(|f| f.get(i)) else {
                        return div().into_any_element();
                    };
                    let selected = this.inspected() == Some(c.hash.as_str());
                    clickable(commit_row(c, false, selected), Focus::Found, i, cx)
                }),
            )
            .size_full()
            .into_any_element(),
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .child(heading(label, None))
            .child(scrolled("search-bar", &self.search.list, body))
            .into_any_element()
    }

    pub fn search_bar(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.refs.as_ref()?;
        let regex = self.search.regex;
        let toggle = quiet_button(
            "search-mode",
            if regex {
                "Regular expression"
            } else {
                "Exact text"
            },
            true,
        )
        .flex_none()
        .occlude()
        .hoverable_tooltip(tip("Switch between exact text and a regular expression"))
        .on_click(cx.listener(move |this, _, _, cx| this.set_search_regex(!regex, cx)));
        let field = div()
            .occlude()
            .flex_shrink(1.0)
            .w(px(FILTER_WIDTH))
            .min_w(px(FILTER_MIN_WIDTH))
            .child(self.search.field.clone());
        Some(
            div()
                .flex()
                .flex_shrink(1.0)
                .min_w_0()
                .items_center()
                .gap(px(space::ITEM_X / 2.0))
                .child(field)
                .child(toggle)
                .into_any_element(),
        )
    }

    pub(super) fn commits_area(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let content = if self.search.active() {
            self.search_results(cx)
        } else {
            let a = self.side(false, cx);
            let b = self.side(true, cx);
            split("commit-lists", &self.splits.commits, a, b).into_any_element()
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .child(div().flex_1().min_h_0().child(content))
            .into_any_element()
    }
}
