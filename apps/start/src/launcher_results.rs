use gpui::{
    ClickEvent, Context, IntoElement, MouseButton, MouseDownEvent, SharedString, Window, div,
    prelude::*,
};
use ui_kit_gpui::scrollbar::{quietly, scrollbar};

use crate::item::{Item, Kind, Target};
use crate::keys::{RunSelected, SelectFirst, SelectLast, SelectNext, SelectPrev};
use crate::launch::Outcome;
use crate::launcher::{Entry, Launcher};
use crate::matching::{self, Candidate, Score};
use crate::result_row::{ResultRow, result_row};

const MAX_RESULTS: usize = 60;
const CREATE_NAMES: [&str; 2] = ["Create command", "New command"];
const SETTINGS_NAMES: [&str; 4] = ["Settings", "Start settings", "Commands", "Preferences"];

fn tag(entry: &Entry) -> &'static str {
    match entry {
        Entry::Create => "Command",
        Entry::Settings => "Start",
        Entry::Item { item, .. } => match item.target.kind() {
            Kind::App => "App",
            Kind::Url => "URL",
            Kind::Command => "Command",
            Kind::Nobs => "",
        },
    }
}

fn label(entry: &Entry) -> SharedString {
    match entry {
        Entry::Create => "Create command...".into(),
        Entry::Settings => "Start Settings".into(),
        Entry::Item { item, .. } => item.name.clone().into(),
    }
}

impl Launcher {
    pub fn refresh(&mut self, keep_selection: bool, cx: &mut Context<Self>) {
        let query = self.search.read(cx).text().to_owned();
        let store = self.store.read(cx);
        let all: Vec<(Item, bool)> = store
            .items()
            .into_iter()
            .map(|i| (i, true))
            .chain(self.apps.iter().cloned().map(|i| (i, false)))
            .collect();
        let candidates: Vec<Candidate> = all
            .iter()
            .map(|(item, user)| Candidate {
                name: &item.name,
                launches: store.launches(item),
                last_used: store.last_used(item),
                user: *user,
                runs: store.runs(item),
            })
            .collect();
        let ranked = matching::rank(&query, &candidates, crate::commands::now());
        let empty = query.trim().is_empty();
        let strong =
            |names: &[&str]| matching::best_of(&query, names).filter(|&s| s >= Score::WordStart);
        let create = if empty {
            Some(Score::Initials)
        } else {
            strong(&CREATE_NAMES)
        };
        let settings = if empty { None } else { strong(&SETTINGS_NAMES) };
        let mut results: Vec<Entry> = ranked
            .iter()
            .take(MAX_RESULTS)
            .map(|&(i, _)| {
                let (item, user) = all[i].clone();
                Entry::Item { item, user }
            })
            .collect();
        let mut builtins: Vec<(Entry, Score)> =
            [(Entry::Settings, settings), (Entry::Create, create)]
                .into_iter()
                .filter_map(|(e, s)| s.map(|s| (e, s)))
                .collect();
        if builtins.is_empty() && results.is_empty() {
            builtins.push((Entry::Create, Score::Initials));
        }
        builtins.sort_by_key(|(_, s)| std::cmp::Reverse(*s));
        for (placed, (entry, score)) in builtins.into_iter().enumerate() {
            let ahead = ranked.iter().filter(|(_, s)| *s >= score).count();
            results.insert((ahead + placed).min(results.len()), entry);
        }
        let previous = self.results.get(self.selected).cloned();
        self.results = results;
        self.selected = previous
            .filter(|_| keep_selection && self.selected > 0)
            .and_then(|p| self.results.iter().position(|e| *e == p))
            .unwrap_or(0);
        self.reveal_selected();
    }

    pub fn result_summary(&self) -> String {
        let items = self
            .results
            .iter()
            .filter(|e| matches!(e, Entry::Item { .. }))
            .count();
        match items {
            0 => "No matches.".into(),
            1 => "1 result".into(),
            n => format!("{n} results"),
        }
    }

    fn reveal_selected(&self) {
        let scroll = self.scroll.clone();
        quietly(&scroll, || self.scroll.scroll_to_item(self.selected));
    }

    fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.results.is_empty() || self.form.is_open() {
            return;
        }
        self.selected = index.min(self.results.len() - 1);
        self.scroll.scroll_to_item(self.selected);
        cx.notify();
    }

    pub fn on_select_prev(&mut self, _: &SelectPrev, _: &mut Window, cx: &mut Context<Self>) {
        let n = self.results.len().max(1);
        self.select((self.selected + n - 1) % n, cx);
    }

    pub fn on_select_next(&mut self, _: &SelectNext, _: &mut Window, cx: &mut Context<Self>) {
        let n = self.results.len().max(1);
        self.select((self.selected + 1) % n, cx);
    }

    pub fn on_select_first(&mut self, _: &SelectFirst, _: &mut Window, cx: &mut Context<Self>) {
        self.select(0, cx);
    }

    pub fn on_select_last(&mut self, _: &SelectLast, _: &mut Window, cx: &mut Context<Self>) {
        self.select(usize::MAX, cx);
    }

    pub fn on_run_selected(&mut self, _: &RunSelected, w: &mut Window, cx: &mut Context<Self>) {
        self.run_selected(w, cx);
    }

    pub fn run_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.form.is_open() {
            return;
        }
        let item = match self.results.get(self.selected) {
            None => return,
            Some(Entry::Create) => return self.open_dialog(None, window, cx),
            Some(Entry::Settings) => {
                crate::window_ctl::hide(window);
                return cx.defer(crate::settings::open);
            }
            Some(Entry::Item { item, .. }) => item.clone(),
        };
        let query = self.search.read(cx).text().to_owned();
        let outcome = crate::launch::run(&item.target);
        crate::window_ctl::hide(window);
        cx.spawn_in(window, async move |this, cx| {
            let result = outcome
                .recv_async()
                .await
                .unwrap_or_else(|_| Outcome::Failed("the launch thread stopped".into()));
            this.update(cx, |l, cx| l.launched(&item, &query, result, cx))
                .ok();
        })
        .detach();
    }

    fn launched(&mut self, item: &Item, query: &str, result: Outcome, cx: &mut Context<Self>) {
        match result {
            Outcome::Opened => {
                let saved = crate::command_dialog::edit_store(&self.store, cx, |s| {
                    s.bump(item, query);
                    s.save()
                });
                if let Err(e) = saved {
                    self.pending = Some(format!("Launch count not saved: {e}"));
                }
            }
            Outcome::Cancelled => {}
            Outcome::Failed(e) => self.pending = Some(format!("Could not open {}: {e}", item.name)),
        }
    }

    pub fn result_list(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let mut rows = div()
            .id("results")
            .size_full()
            .flex()
            .flex_col()
            .py(gpui::px(4.0))
            .overflow_y_scroll()
            .track_scroll(&self.scroll);
        let show_app_icons = self.store.read(cx).show_app_icons;
        for (i, entry) in self.results.iter().enumerate() {
            let user = matches!(entry, Entry::Item { user: true, .. });
            let row = result_row(
                ("result", i),
                ResultRow {
                    icon: match entry {
                        Entry::Create => crate::icons::Icon::Glyph(crate::icons::PLUS),
                        Entry::Settings => crate::icons::Icon::Glyph(crate::icons::GEAR),
                        Entry::Item { item, .. } => {
                            crate::icons::Icon::for_target(&item.target, show_app_icons)
                        }
                    },
                    name: label(entry),
                    tag: tag(entry).into(),
                    nobs: match entry {
                        Entry::Item {
                            item:
                                Item {
                                    target: Target::NobsApp { exe, .. },
                                    ..
                                },
                            ..
                        } => Some(exe.is_none()),
                        _ => None,
                    },
                    highlighted: i == self.selected,
                },
                cx,
            )
            .on_click(cx.listener(move |l, _: &ClickEvent, window, cx| {
                l.selected = i;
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
            rows = rows.child(row);
        }
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(rows)
            .child(scrollbar("results-bar", self.scroll.clone()))
    }
}
