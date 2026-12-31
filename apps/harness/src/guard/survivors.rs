use std::collections::HashMap;
use std::io::Write;
use std::time::{Duration, Instant};

use libc::pid_t;

use super::details;
use super::family::Family;
use super::origins::Origin;
use super::processes;
use super::told::{EndedShell, Survivor};

const SETTLED_AFTER: Duration = Duration::from_secs(1);
const BETWEEN_LOOKS: Duration = Duration::from_millis(500);
const TERMINATE_WAIT: Duration = Duration::from_secs(2);
const STOP: &str = "stop ";
const SHELL: &str = "shell ";

#[derive(Default)]
pub struct Survivors {
    told: Vec<Survivor>,
    left_since: HashMap<pid_t, Instant>,
    look_due: Option<Instant>,
    stopping: Vec<(Instant, Vec<pid_t>)>,
    ended_shells: Vec<(Instant, EndedShell)>,
}

impl Survivors {
    pub fn changed(&mut self) {
        self.look_due
            .get_or_insert_with(|| Instant::now() + BETWEEN_LOOKS);
    }

    pub fn wait(&self) -> Option<Duration> {
        let kills = self.stopping.iter().map(|(due, _)| *due);
        let shells = self.ended_shells.iter().map(|(due, _)| *due);
        let due = kills.chain(shells).chain(self.look_due).min()?;
        Some(due.saturating_duration_since(Instant::now()))
    }

    pub fn asked(&mut self, lines: &str, family: &Family) {
        let pids = lines.lines().filter_map(|line| line.strip_prefix(STOP));
        for pid in pids.filter_map(|pid| pid.trim().parse().ok()) {
            if self.told.iter().any(|survivor| survivor.pid == pid) {
                let tree = processes::tree(pid);
                family.signal_each(&tree, libc::SIGTERM);
                self.stopping.push((Instant::now() + TERMINATE_WAIT, tree));
            }
        }
    }

    pub fn shells_ended(&mut self, lines: &str, family: &Family) {
        let shells = lines.lines().filter_map(|line| line.strip_prefix(SHELL));
        let shells = shells.filter_map(|said| {
            let (pid, ended) = said.trim().split_once(' ')?;
            Some(EndedShell {
                pid: pid.parse().ok()?,
                ended: ended.parse().ok()?,
            })
        });
        for shell in shells {
            let left = from_shell(family, shell);
            if !left.is_empty() {
                family.signal_each(&left, libc::SIGTERM);
                self.ended_shells
                    .push((Instant::now() + TERMINATE_WAIT, shell));
            }
        }
    }

    pub fn go_on(&mut self, family: &Family) {
        let now = Instant::now();
        self.ended_shells.retain(|(due, shell)| {
            let is_due = *due <= now;
            if is_due {
                family.signal_each(&from_shell(family, *shell), libc::SIGKILL);
            }
            !is_due
        });
        self.stopping.retain(|(due, tree)| {
            let is_due = *due <= now;
            if is_due {
                family.signal_each(tree, libc::SIGKILL);
            }
            !is_due
        });
        if self.look_due.is_some_and(|due| due <= now) {
            self.look_due = None;
            self.look(family, now);
        }
    }

    fn look(&mut self, family: &Family, now: Instant) {
        let mut found = Vec::new();
        let mut left = HashMap::new();
        for pid in family.alive() {
            let Some((agent, shell)) = left_behind(family, pid) else {
                continue;
            };
            let since = *self.left_since.get(&shell).unwrap_or(&now);
            left.insert(shell, since);
            let settled = since + SETTLED_AFTER;
            if settled <= now {
                found.extend(survivor(family, pid, agent, shell));
            } else {
                let due = self.look_due.map_or(settled, |due| due.min(settled));
                self.look_due = Some(due);
            }
        }
        self.left_since = left;
        found.sort_by_key(|survivor| (survivor.started, survivor.pid));
        if found != self.told {
            self.told = found;
            self.tell();
        }
    }

    fn tell(&self) {
        if let Ok(line) = serde_json::to_string(&self.told) {
            let mut out = std::io::stdout().lock();
            let _ = writeln!(out, "{line}").and_then(|()| out.flush());
        }
    }
}

fn from_shell(family: &Family, shell: EndedShell) -> Vec<pid_t> {
    let is_another = details::about(shell.pid).is_some_and(|now| now.started > shell.ended);
    if is_another {
        return Vec::new();
    }
    let alive = family.alive();
    alive
        .filter(|pid| family.origin(*pid).agent == Some(shell.pid))
        .collect()
}

fn left_behind(family: &Family, pid: pid_t) -> Option<(pid_t, pid_t)> {
    let Origin { agent, shell } = family.origin(pid);
    let (agent, shell) = (agent?, shell?);
    let is_attended = family.is_alive(agent) && family.is_alive(shell);
    (!is_attended).then_some((agent, shell))
}

fn survivor(family: &Family, pid: pid_t, agent: pid_t, shell: pid_t) -> Option<Survivor> {
    let about = details::about(pid)?;
    let has_parent =
        family.is_alive(about.parent) && family.origin(about.parent).shell == Some(shell);
    if has_parent {
        return None;
    }
    let arguments = details::arguments(pid);
    let shell_arguments = family.shell(shell).to_vec();
    Some(Survivor {
        pid,
        started: about.started,
        name: about.name,
        is_shell: pid == shell || arguments == shell_arguments,
        arguments,
        agent,
        shell,
        shell_arguments,
    })
}
