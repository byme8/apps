use std::collections::{HashMap, HashSet};

use libc::pid_t;

use super::details;
use super::processes::Process;

#[derive(Clone, Copy, Default)]
pub struct Origin {
    pub agent: Option<pid_t>,
    pub shell: Option<pid_t>,
}

impl Origin {
    fn of_child(self, child: pid_t) -> Self {
        match self {
            Self { agent: None, .. } => Self {
                agent: Some(child),
                shell: None,
            },
            Self { shell: None, .. } => Self {
                shell: Some(child),
                ..self
            },
            known => known,
        }
    }
}

#[derive(Default)]
pub struct Origins {
    known: HashMap<pid_t, Origin>,
    shells: HashMap<pid_t, Vec<String>>,
}

impl Origins {
    pub fn of(leader: pid_t) -> Self {
        Self {
            known: HashMap::from([(leader, Origin::default())]),
            shells: HashMap::new(),
        }
    }

    pub fn get(&self, pid: pid_t) -> Origin {
        self.known.get(&pid).copied().unwrap_or_default()
    }

    pub fn shell(&self, shell: pid_t) -> &[String] {
        self.shells.get(&shell).map_or(&[], Vec::as_slice)
    }

    pub fn born(&mut self, child: pid_t, parent: pid_t) {
        let origin = self.get(parent).of_child(child);
        self.known.insert(child, origin);
    }

    pub fn found(&mut self, process: &Process) -> bool {
        let leaders = [process.group, process.session];
        let origin = leaders.iter().find_map(|leader| self.known.get(leader));
        let Some(origin) = origin.copied() else {
            return false;
        };
        self.known.entry(process.pid).or_insert(origin);
        true
    }

    pub fn read_shell(&mut self, pid: pid_t) {
        let Origin { agent, shell } = self.get(pid);
        let Some(agent) = agent.filter(|_| shell == Some(pid)) else {
            return;
        };
        if self.shells.contains_key(&pid) {
            return;
        }
        let arguments = details::arguments(pid);
        if !arguments.is_empty() && arguments != details::arguments(agent) {
            self.shells.insert(pid, arguments);
        }
    }

    pub fn keep(&mut self, is_used: impl Fn(pid_t) -> bool) {
        self.known.retain(|pid, _| is_used(*pid));
        let used = self.known.values().filter_map(|origin| origin.shell);
        let used: HashSet<pid_t> = used.collect();
        self.shells.retain(|shell, _| used.contains(shell));
    }
}
