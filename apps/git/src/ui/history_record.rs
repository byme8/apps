use std::time::Duration;

use gpui::{AppContext, Context};

use super::history::now;
use super::shell::Shell;
use crate::git::cmd::GitResult;
use crate::git::history_compare::{self, Context as CompareContext};
use crate::git::history_scan::{self, Scan};
use crate::tabs_state;

impl Shell {
    pub fn record(&mut self, scan: GitResult<Scan>, cx: &mut Context<Self>) {
        let Some(root) = self.repo.clone().filter(|_| !self.busy()) else {
            return;
        };
        let key = tabs_state::key(&root);
        let operations = self.history.operations;
        let entry = self.history.of.entry(key.clone()).or_default();
        let scan = match scan {
            Ok(scan) => scan,
            Err(e) => {
                entry.error = Some(e.message);
                return;
            }
        };
        if entry.running {
            entry.pending = Some(scan);
            return;
        }
        entry.running = true;
        let known = entry.history.as_ref().map(|h| h.known.clone());
        let away = std::mem::take(&mut entry.away);
        let op = entry.op.clone();
        let resets = entry.resets;
        let time = now();
        let task = cx.background_spawn(async move {
            let context = CompareContext { op, away };
            history_compare::compare(&root, known.as_deref(), scan, context)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |shell, cx| {
                let reset = shell.history.of.get(&key).map(|e| e.resets) != Some(resets);
                let rewritten = reset || shell.busy() || shell.history.operations != operations;
                let settled = !rewritten && shell.history.settle(&key, time, result);
                let Some(entry) = shell.history.of.get_mut(&key) else {
                    return;
                };
                entry.running = false;
                entry.away |= away && !settled && !reset;
                let pending = entry.pending.take();
                let retry = entry.retry;
                if shell.repo.as_deref().map(tabs_state::key).as_ref() != Some(&key) {
                    return;
                }
                match pending {
                    Some(scan) => shell.record(Ok(scan), cx),
                    None if !settled && !rewritten && !retry.is_zero() => {
                        shell.record_later(retry, cx)
                    }
                    None => {}
                }
                shell.rebuild_history(cx);
            });
        })
        .detach();
    }

    fn record_later(&mut self, after: Duration, cx: &mut Context<Self>) {
        let Some(root) = self.repo.clone() else {
            return;
        };
        let resets = self.history.of(&root).map(|e| e.resets);
        let operations = self.history.operations;
        let key = tabs_state::key(&root);
        let later = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(after).await;
            let read = root.clone();
            let scan = cx
                .background_spawn(async move { history_scan::read(&read) })
                .await;
            let _ = this.update(cx, |shell, cx| {
                let same = shell.history.of(&root).map(|e| e.resets) == resets
                    && shell.history.operations == operations;
                if same && shell.repo.as_ref() == Some(&root) {
                    shell.record(scan, cx);
                }
            });
        });
        if let Some(entry) = self.history.of.get_mut(&key) {
            entry.later = Some(later);
        }
    }
}
