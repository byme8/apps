use gpui::{Context, Window};
use ui_kit_gpui::scrollbar::quietly;

use crate::item::{Item, Kind};
use crate::keys::{RunSelected, SelectFirst, SelectLast, SelectNext, SelectPrev};
use crate::launch::Outcome;
use crate::launcher::{Entry, Launcher};
use crate::matching::{self, Candidate, Score};

const MAX_RESULTS: usize = 60;
const CREATE_NAMES: [&str; 2] = ["Create command", "New command"];
const SETTINGS_NAMES: [&str; 4] = ["Settings", "Start settings", "Commands", "Preferences"];
const PATH_NAMES: [&str; 2] = ["Path", "Edit path"];
const ENV_NAMES: [&str; 4] = [
    "Environment variables",
    "Env",
    "Variables",
    "Edit environment",
];
const WEBCAM_NAMES: [&str; 4] = ["Webcam", "Camera", "Microphone", "Mic test"];

fn row_child(row: usize) -> usize {
    row + 1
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
        let path = if empty { None } else { strong(&PATH_NAMES) };
        let env = if empty { None } else { strong(&ENV_NAMES) };
        let webcam = if empty { None } else { strong(&WEBCAM_NAMES) };
        let mut results: Vec<Entry> = ranked
            .iter()
            .take(MAX_RESULTS)
            .map(|&(i, _)| {
                let (item, user) = all[i].clone();
                Entry::Item { item, user }
            })
            .collect();
        let mut builtins: Vec<(Entry, Score)> = [
            (Entry::Path, path),
            (Entry::Env, env),
            (Entry::Webcam, webcam),
            (Entry::Settings, settings),
            (Entry::Create, create),
        ]
        .into_iter()
        .filter_map(|(e, s)| s.map(|s| (e, s)))
        .chain(self.audio_entries(&query))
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
        self.move_highlight(false);
        self.reveal_selected();
        self.start_statuses(cx);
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
        quietly(&scroll, || {
            self.scroll.scroll_to_item(row_child(self.selected))
        });
    }

    fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.results.is_empty() || self.form.is_open() {
            return;
        }
        let from = self.selected;
        self.selected = index.min(self.results.len() - 1);
        self.move_highlight(self.selected.abs_diff(from) == 1);
        self.scroll.scroll_to_item(row_child(self.selected));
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
            Some(entry @ (Entry::Path | Entry::Env)) => {
                let path = *entry == Entry::Path;
                self.hide_for_own_window(window);
                return cx.defer(move |cx| crate::env_window::open(path, cx));
            }
            Some(Entry::Webcam) => {
                self.hide_for_own_window(window);
                return cx.defer(crate::webcam_window::open);
            }
            Some(Entry::Settings) => {
                self.hide_for_own_window(window);
                return cx.defer(crate::settings::open);
            }
            Some(Entry::Audio(device)) => return self.run_audio(device.clone(), window, cx),
            Some(Entry::Item { item, .. }) => item.clone(),
        };
        if item.target.kind() == Kind::Status {
            return self.run_status(&item, true, cx);
        }
        let query = self.search.read(cx).text().to_owned();
        let outcome = crate::launch::run(&item.target);
        self.hide(window);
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
}
