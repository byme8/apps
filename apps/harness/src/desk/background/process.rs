use std::collections::BTreeMap;

use crate::guard::told::Survivor;
use crate::server::work::{ShellLook, TaskState};
use crate::thread::ThreadId;

pub struct Owner {
    pub thread: ThreadId,
    pub look: ShellLook,
}

pub struct Process {
    pub pid: i32,
    pub started: u64,
    pub name: String,
    pub from: Option<String>,
    pub state: TaskState,
    pub ended: Option<u64>,
    pub is_stopping: bool,
}

impl Process {
    pub fn of(survivor: &Survivor, look: &ShellLook) -> Self {
        let from = look.command_in(&survivor.shell_arguments);
        let own = survivor.arguments.join(" ");
        let own = if own.trim().is_empty() {
            survivor.name.clone()
        } else {
            own
        };
        Self {
            pid: survivor.pid,
            started: survivor.started,
            name: from.clone().filter(|_| survivor.is_shell).unwrap_or(own),
            from,
            state: TaskState::Working,
            ended: None,
            is_stopping: false,
        }
    }

    pub fn id(&self) -> String {
        format!("process-{}-{}", self.pid, self.started)
    }

    pub fn is(&self, survivor: &Survivor) -> bool {
        self.pid == survivor.pid && self.started == survivor.started
    }

    pub fn is_working(&self) -> bool {
        self.state == TaskState::Working
    }

    pub fn end(&mut self, now: u64) {
        if self.is_working() {
            self.state = if self.is_stopping {
                TaskState::Stopped
            } else {
                TaskState::Ended
            };
            self.ended = Some(now);
        }
    }
}

pub fn by_thread(
    survivors: &[Survivor],
    owners: &BTreeMap<i32, Owner>,
) -> BTreeMap<ThreadId, Vec<Survivor>> {
    let mut found: BTreeMap<ThreadId, Vec<Survivor>> = BTreeMap::new();
    for survivor in survivors {
        let owner = owners.get(&survivor.agent);
        if let Some(owner) = owner.filter(|owner| owner.look.fits(&survivor.shell_arguments)) {
            found
                .entry(owner.thread)
                .or_default()
                .push(survivor.clone());
        }
    }
    found
}
