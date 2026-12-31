use std::collections::BTreeMap;

use crate::desk::talk::Talk;
use crate::desk::windows::Window;
use crate::desk::{Desk, WindowName};
use crate::link::around::details::RunFoot;
use crate::link::change::Asks;
use crate::link::scope::Scope;
use crate::link::threads::{Mark, RunItem};
use crate::thread::ThreadId;
use crate::thread::sub_agents::SubAgent;

pub fn foot(talk: &Talk, window: &Window) -> Option<RunFoot> {
    let run = window.open.as_ref()?.sub_agent.as_ref()?;
    let run = talk.thread.run(run)?;
    let own = talk.thread.request_in(run);
    let any = own.or_else(|| talk.thread.any_request());
    Some(RunFoot {
        has_reported: run.about.is_working() || !run.has_only_task(),
        asks: own.map(|asks| {
            if asks.is_permission {
                Asks::Permission
            } else {
                Asks::Question
            }
        }),
        request: any.map(|asks| asks.request),
    })
}

pub fn working(talk: &Talk) -> Vec<RunItem> {
    let thread = &talk.thread;
    let working = thread.sub_agents().iter().filter(|run| run.is_working());
    let item = |about: &SubAgent| {
        let asks = thread.run(&about.id).and_then(|run| thread.request_in(run));
        RunItem {
            thread: thread.id.0,
            id: about.id.clone(),
            name: about.name.clone(),
            about: about.kind.clone(),
            mark: match asks {
                Some(asks) if asks.is_permission => Mark::Waiting,
                Some(_) => Mark::Asking,
                None => Mark::Working,
            },
            level: 0,
        }
    };
    working.map(item).collect()
}

impl Desk {
    fn has_run(&self, thread: ThreadId, run: &str) -> bool {
        let talk = self.talks.get(&thread);
        talk.is_some_and(|talk| talk.thread.run(run).is_some())
    }

    pub(super) fn show_scope(&mut self, name: WindowName, scope: Scope) {
        let thread = ThreadId(scope.thread);
        let run = scope.sub_agent.as_deref();
        if self.open_in(name) != Some(thread) || !run.is_none_or(|run| self.has_run(thread, run)) {
            return;
        }
        if let Some(window) = self.window_mut(name) {
            window.open = Some(scope);
        }
    }

    pub(super) fn follow_scopes(&mut self) {
        let mut shown: BTreeMap<ThreadId, Vec<String>> = BTreeMap::new();
        for at in 0..self.windows.len() {
            let Some(scope) = self.windows[at].open.clone() else {
                continue;
            };
            let thread = ThreadId(scope.thread);
            let Some(run) = scope.sub_agent else {
                continue;
            };
            if self.has_run(thread, &run) {
                shown.entry(thread).or_default().push(run);
            } else if let Some(open) = &mut self.windows[at].open {
                open.sub_agent = None;
            }
        }
        for (thread, talk) in &mut self.talks {
            let runs = shown.get(thread);
            talk.keep_runs(runs.map_or(&[], Vec::as_slice));
        }
    }
}
