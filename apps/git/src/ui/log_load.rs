use std::sync::mpsc::{self, TryRecvError};
use std::time::{Duration, Instant};

use gpui::{Context, px};
use ui_kit_gpui::columns::ROW_HEIGHT;
use ui_kit_gpui::selection::Glide;

use super::log_model::LogModel;
use super::scroll_keep::ScrollKeep;
use super::shell::Shell;
use crate::git::log::{LogEvent, LogScope, spawn_log};

const POLL: Duration = Duration::from_millis(30);
const DEBOUNCE: Duration = Duration::from_millis(120);

impl Shell {
    pub fn load_log(&mut self, scope: LogScope, cx: &mut Context<Self>) {
        self.start_log(scope, None, cx);
    }

    pub fn reload_log(&mut self, scope: LogScope, cx: &mut Context<Self>) {
        let keep = (self.log.len() > 0)
            .then(|| ScrollKeep::of(&self.log_list, |row| self.log.hash_at(row)));
        self.start_log(scope, keep, cx);
    }

    fn start_log(
        &mut self,
        scope: LogScope,
        scroll: Option<ScrollKeep<String>>,
        cx: &mut Context<Self>,
    ) {
        let Some(repo) = self.repo.clone() else {
            return;
        };
        let keep = self
            .log
            .selected
            .and_then(|i| self.log.commits.get(i))
            .map(|c| c.hash.clone());
        let query = self.log_filter.read(cx).text().to_owned();
        let now = Instant::now();
        let delay = DEBOUNCE.saturating_sub(now.duration_since(self.log.switched));
        self.log.switched = now;
        self.log.loading = true;
        self.log_handle = None;
        self.log_gen += 1;
        let generation = self.log_gen;
        let mut staged = LogModel::new(self.head.hash.clone(), &query);
        staged.pending = keep;
        staged.loading = true;
        staged.switched = now;
        staged.keep = scroll;
        let (tx, rx) = mpsc::channel();
        cx.spawn(async move |this, cx| {
            if !delay.is_zero() {
                cx.background_executor().timer(delay).await;
            }
            if this
                .read_with(cx, |shell, _| shell.log_gen != generation)
                .ok()
                != Some(false)
            {
                return;
            }
            let handle = spawn_log(repo, scope, move |event| {
                let _ = tx.send(event);
            });
            let mut handle = Some(handle);
            let mut staged = Some(staged);
            loop {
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
                        if let Some(h) = handle.take() {
                            shell.log_handle = Some(h);
                        }
                        for event in events {
                            match staged.take() {
                                Some(model) => staged = shell.stage(model, event, cx),
                                None => shell.on_log_event(event, cx),
                            }
                        }
                        true
                    })
                    .unwrap_or(false);
                if !live || closed {
                    break;
                }
                cx.background_executor().timer(POLL).await;
            }
        })
        .detach();
        cx.notify();
    }

    fn stage(
        &mut self,
        mut model: LogModel,
        event: LogEvent,
        cx: &mut Context<Self>,
    ) -> Option<LogModel> {
        match event {
            LogEvent::Chunk(chunk) => {
                let top = model.keep.as_ref().and_then(ScrollKeep::top_key);
                let reached = top.is_none_or(|hash| chunk.iter().any(|c| c.hash == *hash));
                model.push(chunk);
                if !reached {
                    return Some(model);
                }
            }
            LogEvent::Done(result) => {
                model.loading = false;
                model.pending = None;
                if let Err(e) = result {
                    model.error = Some(e.message);
                }
            }
        }
        model.set_head(self.head.hash.clone());
        self.log = model;
        match &self.log.keep {
            Some(keep) => keep.restore(
                &self.log_list,
                (0..self.log.len()).map(|row| self.log.hash_at(row).unwrap_or_default()),
            ),
            None => {
                self.log_list.reset(self.log.len());
                self.uniform(&self.log_list.clone());
            }
        }
        self.chrome.log_glide = Glide::default();
        match self.log.selected {
            Some(i) => {
                self.select_commit(i, cx);
                if self.log.keep.is_none() {
                    self.reveal_commit();
                }
            }
            None if self.log.pending.is_none() => self.select_first(cx),
            None => {}
        }
        cx.notify();
        None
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
                        self.chrome.log_glide = Glide::default();
                    } else {
                        self.log_list.splice(before..before, added);
                    }
                    self.uniform(&self.log_list.clone());
                }
                match (had, self.log.selected) {
                    (None, Some(i)) => {
                        self.select_commit(i, cx);
                        if self.log.keep.is_none() {
                            self.reveal_commit();
                        }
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
        self.chrome.log_glide = Glide::default();
        self.uniform(&self.log_list.clone());
        self.reveal_commit();
    }
}
