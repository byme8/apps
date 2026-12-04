use std::collections::HashMap;

use gpui::Context;
use ui_kit_gpui::motion::ease;

use crate::item::{Item, Target};
use crate::launcher::{Entry, Launcher};
use crate::result_row::RowStatus;
use crate::status::{StatusResult, StatusRun};

const FADE: f64 = 0.20;

enum State {
    Running { _process: StatusRun },
    Done { result: StatusResult, at: f64 },
}

#[derive(Default)]
pub struct StatusCache {
    entries: HashMap<String, (u64, State)>,
    next_run: u64,
}

fn key(item: &Item) -> Option<(String, &str, &str)> {
    match &item.target {
        Target::Status { line, display } => {
            Some((format!("{}\0{line}\0{display}", item.name), line, display))
        }
        _ => None,
    }
}

impl StatusCache {
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn row(&self, item: &Item, now: f64) -> Option<RowStatus> {
        let (key, ..) = key(item)?;
        let (_, state) = self.entries.get(&key)?;
        Some(match state {
            State::Running { .. } => RowStatus::Running(now),
            State::Done { result, at } => {
                let alpha = ease(now - at, FADE);
                match result {
                    StatusResult::Text(t) => RowStatus::Text(t.clone().into(), alpha),
                    StatusResult::Error(e) => RowStatus::Error(e.clone().into(), alpha),
                }
            }
        })
    }

    pub fn animating(&self, now: f64) -> bool {
        self.entries.values().any(|(_, s)| match s {
            State::Running { .. } => true,
            State::Done { at, .. } => now - at < FADE,
        })
    }
}

impl Launcher {
    pub fn start_statuses(&mut self, cx: &mut Context<Self>) {
        if crate::fixture::active() {
            return;
        }
        let items: Vec<Item> = self
            .results
            .iter()
            .filter_map(|e| match e {
                Entry::Item { item, .. } => Some(item.clone()),
                _ => None,
            })
            .collect();
        for item in items {
            self.run_status(&item, false, cx);
        }
    }

    pub fn run_status(&mut self, item: &Item, again: bool, cx: &mut Context<Self>) {
        let Some((key, line, display)) = key(item) else {
            return;
        };
        match self.status.entries.get(&key) {
            Some((_, State::Running { .. })) => return,
            Some(_) if !again => return,
            _ => {}
        }
        let run = self.status.next_run;
        self.status.next_run += 1;
        let process = crate::status::run(line, display);
        let receiver = process.rx.clone();
        let state = State::Running { _process: process };
        self.status.entries.insert(key.clone(), (run, state));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = receiver
                .recv_async()
                .await
                .unwrap_or_else(|_| StatusResult::Error("The status thread stopped".into()));
            this.update(cx, |l, cx| {
                let at = l.clock();
                if let Some(entry) = l.status.entries.get_mut(&key).filter(|(r, _)| *r == run) {
                    entry.1 = State::Done { result, at };
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}
