use std::sync::mpsc::{self, TryRecvError};
use std::time::Duration;

use gpui::{Context, px};
use ui_kit_gpui::columns::ROW_HEIGHT;

use super::log_model::LogModel;
use super::shell::Shell;
use crate::git::log::{LogEvent, LogScope, spawn_log};

const POLL: Duration = Duration::from_millis(30);

impl Shell {
    pub fn load_log(&mut self, scope: LogScope, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else {
            return;
        };
        let keep = self
            .log
            .selected
            .and_then(|i| self.log.commits.get(i))
            .map(|c| c.hash.clone());
        let query = self.log_filter.read(cx).text().to_owned();
        self.log = LogModel::new(self.head.hash.clone(), &query);
        self.log.pending = keep;
        self.log.loading = true;
        self.log_list.reset(0);
        self.log_gen += 1;
        let generation = self.log_gen;
        let (tx, rx) = mpsc::channel();
        self.log_handle = Some(spawn_log(repo, scope, move |event| {
            let _ = tx.send(event);
        }));
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(POLL).await;
                let mut events = Vec::new();
                let mut closed = false;
                loop {
                    match rx.try_recv() {
                        Ok(event) => events.push(event),
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            closed = true;
                            break;
                        }
                    }
                }
                let live = this
                    .update(cx, |shell, cx| {
                        if shell.log_gen != generation {
                            return false;
                        }
                        for event in events {
                            shell.on_log_event(event, cx);
                        }
                        true
                    })
                    .unwrap_or(false);
                if !live || closed {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    fn on_log_event(&mut self, event: LogEvent, cx: &mut Context<Self>) {
        match event {
            LogEvent::Chunk(chunk) => {
                let before = self.log.len();
                let had = self.log.selected;
                let added = self.log.push(chunk);
                if added > 0 {
                    if before == 0 {
                        self.log_list.reset(added);
                    } else {
                        self.log_list.splice(before..before, added);
                    }
                    self.uniform(&self.log_list.clone());
                }
                match (had, self.log.selected) {
                    (None, Some(i)) => {
                        self.select_commit(i, cx);
                        self.reveal_commit();
                    }
                    (None, None) if self.log.pending.is_none() => self.select_first(cx),
                    _ => {}
                }
            }
            LogEvent::Done(result) => {
                self.log.loading = false;
                self.log.pending = None;
                if let Err(e) = result {
                    self.log.error = Some(e.message);
                }
                if self.log.selected.is_none() {
                    self.select_first(cx);
                }
            }
        }
        cx.notify();
    }

    fn select_first(&mut self, cx: &mut Context<Self>) {
        if let Some(i) = self.log.index(0) {
            self.select_commit(i, cx);
        }
    }

    pub fn uniform(&self, list: &gpui::ListState) {
        let _ = list.clone().with_uniform_item_height(px(ROW_HEIGHT));
    }

    pub fn select_commit(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(hash) = self.log.commits.get(index).map(|c| c.hash.clone()) else {
            return;
        };
        self.log.selected = Some(index);
        self.load_details(hash, cx);
        cx.notify();
    }

    pub fn reveal_commit(&self) {
        if let Some(row) = self.log.selected_row() {
            self.log_list.scroll_to_reveal_item(row);
        }
    }

    pub fn reset_log_rows(&mut self) {
        self.log_list.reset(self.log.len());
        self.uniform(&self.log_list.clone());
        self.reveal_commit();
    }
}
