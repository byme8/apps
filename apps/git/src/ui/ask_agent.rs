use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use gpui::{
    AppContext, Bounds, ClipboardItem, Context, Entity, FocusHandle, Focusable, Pixels,
    Subscription, Window,
};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};

use super::compare::FileDiffPane;
use super::dialogs::Dialog;
use super::shell::{Shell, View};
use crate::harness::{self, HarnessThread, ProjectThreads, Snippet, Taken};
use crate::recent;

const MAX_REPOS: usize = 12;

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

pub struct ThreadList {
    pub harness: &'static str,
    pub groups: Option<Result<Vec<ProjectThreads>, String>>,
}

pub struct AskAgent {
    id: u64,
    pub snippet: Snippet,
    pub near: Option<Bounds<Pixels>>,
    pub comment: Entity<TextField>,
    pub lists: Vec<ThreadList>,
    pub sending: Option<String>,
    pub error: Option<String>,
    pub send_focus: HashMap<String, FocusHandle>,
    pub opened: Instant,
    pane: Entity<FileDiffPane>,
    _events: Subscription,
}

impl AskAgent {
    pub fn focus(&self, cx: &gpui::App) -> FocusHandle {
        self.comment.focus_handle(cx)
    }

    pub fn can_send(&self, cx: &gpui::App) -> bool {
        self.sending.is_none() && !self.comment.read(cx).text().trim().is_empty()
    }

    fn take_list(
        &mut self,
        i: usize,
        groups: Result<Vec<ProjectThreads>, String>,
        cx: &mut gpui::App,
    ) {
        for t in groups.iter().flatten().flat_map(|g| &g.threads) {
            self.send_focus
                .entry(t.id.clone())
                .or_insert_with(|| cx.focus_handle());
        }
        if let Some(list) = self.lists.get_mut(i) {
            list.groups = Some(groups);
        }
    }
}

impl Shell {
    pub fn active_diff_pane(&self, cx: &gpui::App) -> Option<Entity<FileDiffPane>> {
        match (self.changes.mode, self.view) {
            (mode, _) if mode.in_work() => {
                self.changes.tabs.active_tab().and_then(|t| t.pane.clone())
            }
            (_, View::Compare) => self.compare.as_ref().map(|c| c.read(cx).diff_pane()),
            _ => self.diff.clone(),
        }
    }

    fn ask_agent_dialog(&mut self) -> Option<&mut AskAgent> {
        match &mut self.ops.dialog {
            Some(Dialog::Agent(a)) => Some(a),
            _ => None,
        }
    }

    fn ask_agent_dialog_by(&mut self, id: u64) -> Option<&mut AskAgent> {
        self.ask_agent_dialog().filter(|a| a.id == id)
    }

    fn agent_repos(&self) -> Vec<PathBuf> {
        let mut repos: Vec<PathBuf> = self.repo.iter().cloned().collect();
        for r in self.recent.iter().filter(|r| r.exists()) {
            if repos.len() < MAX_REPOS && !repos.iter().any(|p| recent::same(p, &r.path)) {
                repos.push(r.path.clone());
            }
        }
        repos
    }

    pub fn ask_agent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.repo.is_none() || !self.chords_live() {
            return;
        }
        let pane = self.active_diff_pane(cx);
        let found = pane.and_then(|p| p.read(cx).snippet(cx).map(|s| (p, s)));
        let Some((pane, snippet)) = found else {
            let note = "Select lines in the diff to cite them.";
            self.ops.note = Some((note.into(), true));
            cx.notify();
            return;
        };
        let near = pane.update(cx, |p, cx| p.hide_cite(cx));
        let comment = cx.new(|cx| {
            TextField::new(cx)
                .multiline(2, 6)
                .bare()
                .with_placeholder("What should the agent do with these lines?")
                .with_label("Comment")
        });
        let events = cx.subscribe_in(
            &comment,
            window,
            |shell, _, e: &TextFieldEvent, w, cx| match e {
                TextFieldEvent::Cancel => {
                    shell.close_overlay(w, cx);
                }
                TextFieldEvent::Changed => {
                    if let Some(a) = shell.ask_agent_dialog().filter(|a| !a.lists.is_empty()) {
                        a.error = None;
                    }
                    cx.notify();
                }
                TextFieldEvent::Submit => {}
            },
        );
        let names = harness::available();
        let lists = names
            .iter()
            .map(|&harness| ThreadList {
                harness,
                groups: None,
            })
            .collect();
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let dialog = AskAgent {
            id,
            snippet,
            near,
            comment,
            lists,
            sending: None,
            error: names
                .is_empty()
                .then(|| "No agent harness is installed. Install Harness or T3 Code.".into()),
            send_focus: HashMap::new(),
            opened: Instant::now(),
            pane,
            _events: events,
        };
        self.ask(Dialog::Agent(dialog), window, cx);
        let repos = self.agent_repos();
        for (i, name) in names.into_iter().enumerate() {
            let repos = repos.clone();
            cx.spawn(async move |this, cx| {
                let groups = cx
                    .background_spawn(async move { harness::list(name, &repos) })
                    .await;
                let _ = this.update(cx, |shell, cx| {
                    if let Some(a) = shell.ask_agent_dialog_by(id) {
                        a.take_list(i, groups, cx);
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    pub fn send_to_agent(
        &mut self,
        thread: HarnessThread,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.ask_agent_dialog().filter(|a| a.sending.is_none()) else {
            return;
        };
        let comment = a.comment.read(cx).text().trim().to_string();
        if comment.is_empty() {
            return;
        }
        let message = harness::compose(&a.snippet, &comment);
        let id = a.id;
        a.sending = Some(thread.id.clone());
        a.error = None;
        cx.spawn_in(window, async move |this, cx| {
            let target = thread.clone();
            let sent = cx
                .background_spawn(async move { harness::send(&target, &message) })
                .await;
            let _ = this.update_in(cx, |shell, window, cx| {
                shell.sent(id, thread, sent, window, cx)
            });
        })
        .detach();
        cx.notify();
    }

    pub fn copy_for_agent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(a) = self.ask_agent_dialog().filter(|a| a.sending.is_none()) else {
            return;
        };
        let message = harness::compose(&a.snippet, a.comment.read(cx).text());
        let pane = a.pane.clone();
        cx.write_to_clipboard(ClipboardItem::new_string(message.trim_end().into()));
        self.close_overlay(window, cx);
        pane.update(cx, |p, cx| p.clear_selection(cx));
        self.ops.note = Some(("Message copied.".into(), false));
        cx.notify();
    }

    fn sent(
        &mut self,
        id: u64,
        thread: HarnessThread,
        sent: Result<Taken, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.ask_agent_dialog_by(id) else {
            return;
        };
        a.sending = None;
        match sent {
            Ok(taken) => {
                let pane = a.pane.clone();
                self.close_overlay(window, cx);
                pane.update(cx, |p, cx| p.clear_selection(cx));
                let to = format!("\u{201c}{}\u{201d} in {}", thread.title, thread.harness);
                let note = match taken {
                    Taken::Sent => format!("Sent to {to}."),
                    Taken::Waits => format!("Sent to {to}, where it waits for you."),
                };
                self.ops.note = Some((note, false));
            }
            Err(e) => a.error = Some(format!("{} did not take it: {e}", thread.harness)),
        }
        cx.notify();
    }
}
