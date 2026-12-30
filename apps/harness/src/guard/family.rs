use std::collections::HashSet;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::time::{Duration, Instant};

use libc::{c_int, kevent, pid_t, timespec};

use super::lifeline;
use super::origins::{Origin, Origins};
use super::processes::{self, Orphans, Process};

const LIFELINE: usize = libc::STDIN_FILENO as usize;

pub enum Happened {
    AppEnded,
    Asked(String),
    LeaderEnded,
    FamilyChanged,
    Nothing,
}

pub struct Family {
    queue: OwnedFd,
    leader: pid_t,
    alive: HashSet<pid_t>,
    origins: Origins,
    between_looks: Duration,
    looked_at: Instant,
    look_due: Option<Instant>,
    orphans: Orphans,
}

impl Family {
    pub fn of(leader: pid_t, between_looks: Duration) -> Option<Self> {
        // SAFETY: kqueue takes no arguments and returns a new descriptor or -1.
        let queue = unsafe { libc::kqueue() };
        if queue < 0 {
            return None;
        }
        // SAFETY: the descriptor was just created and nothing else owns it.
        let queue = unsafe { OwnedFd::from_raw_fd(queue) };
        let mut family = Self {
            queue,
            leader,
            alive: HashSet::from([leader]),
            origins: Origins::of(leader),
            between_looks,
            looked_at: Instant::now(),
            look_due: None,
            orphans: Orphans::default(),
        };
        let watched = family.watch(LIFELINE, libc::EVFILT_READ, 0) && family.watch_process(leader);
        family.adopt_children(leader);
        watched.then_some(family)
    }

    fn watch(&self, ident: usize, filter: i16, notes: u32) -> bool {
        let change = kevent {
            ident,
            filter,
            flags: libc::EV_ADD | libc::EV_CLEAR,
            fflags: notes,
            data: 0,
            udata: std::ptr::null_mut(),
        };
        let nothing = std::ptr::null_mut();
        // SAFETY: `change` outlives the call and the count of 1 matches it; no events are read back.
        let added = unsafe {
            libc::kevent(
                self.queue.as_raw_fd(),
                &raw const change,
                1,
                nothing,
                0,
                std::ptr::null(),
            )
        };
        added == 0
    }

    fn watch_process(&self, pid: pid_t) -> bool {
        let notes = libc::NOTE_FORK | libc::NOTE_EXEC | libc::NOTE_EXIT;
        self.watch(pid as usize, libc::EVFILT_PROC, notes)
    }

    fn adopt(&mut self, pid: pid_t) {
        if pid == std::process::id() as pid_t || self.alive.contains(&pid) {
            return;
        }
        if self.watch_process(pid) {
            self.alive.insert(pid);
            self.origins.read_shell(pid);
            self.adopt_children(pid);
        }
    }

    fn adopt_children(&mut self, parent: pid_t) {
        for child in processes::children(parent) {
            if !self.alive.contains(&child) {
                self.origins.born(child, parent);
            }
            self.adopt(child);
        }
    }

    fn adopt_if_own(&mut self, process: &Process) {
        if self.origins.found(process) {
            self.adopt(process.pid);
        }
    }

    pub fn alive(&self) -> impl Iterator<Item = pid_t> {
        self.alive.iter().copied()
    }

    pub fn is_alive(&self, pid: pid_t) -> bool {
        self.alive.contains(&pid)
    }

    pub fn origin(&self, pid: pid_t) -> Origin {
        self.origins.get(pid)
    }

    pub fn shell(&self, shell: pid_t) -> &[String] {
        self.origins.shell(shell)
    }

    pub fn signal_each(&self, pids: &[pid_t], signal: c_int) {
        for &pid in pids.iter().filter(|pid| self.alive.contains(pid)) {
            // SAFETY: kill takes plain integers; the pid was alive at the last event, and an exited one only fails.
            unsafe { libc::kill(pid, signal) };
        }
    }

    pub fn is_over(&self) -> bool {
        self.alive.is_empty() && self.look_due.is_none()
    }

    fn look_for_orphans(&mut self) {
        let due = self.looked_at + self.between_looks;
        if Instant::now() >= due {
            self.adopt_orphans();
        } else {
            for orphan in self.orphans.new_ones() {
                self.adopt_if_own(&orphan);
            }
            self.look_due = Some(due);
        }
    }

    fn adopt_orphans(&mut self) {
        self.look_due = None;
        loop {
            let known = self.alive.len();
            for process in processes::all() {
                self.adopt_if_own(&process);
            }
            if self.alive.len() == known {
                break;
            }
        }
        self.forget_unused_leaders();
        self.looked_at = Instant::now();
    }

    fn forget_unused_leaders(&mut self) {
        let used: HashSet<pid_t> = processes::all()
            .iter()
            .flat_map(|process| [process.group, process.session])
            .collect();
        let alive = &self.alive;
        self.origins
            .keep(|id| alive.contains(&id) || used.contains(&id));
    }

    pub fn next(&mut self, wait: Option<Duration>) -> Happened {
        let now = Instant::now();
        let look = self.look_due.map(|due| due.saturating_duration_since(now));
        if look.is_some_and(|look| look.is_zero()) {
            self.adopt_orphans();
            return Happened::FamilyChanged;
        }
        let limit = wait.into_iter().chain(look).min().map(|wait| timespec {
            tv_sec: wait.as_secs() as libc::time_t,
            tv_nsec: wait.subsec_nanos().into(),
        });
        let limit = limit.as_ref().map_or(std::ptr::null(), std::ptr::from_ref);
        let mut event = kevent {
            ident: 0,
            filter: 0,
            flags: 0,
            fflags: 0,
            data: 0,
            udata: std::ptr::null_mut(),
        };
        // SAFETY: `event` has room for the one event asked for, and `limit` is null or outlives the call.
        let count = unsafe {
            libc::kevent(
                self.queue.as_raw_fd(),
                std::ptr::null(),
                0,
                &raw mut event,
                1,
                limit,
            )
        };
        if count < 1 {
            return Happened::Nothing;
        }
        let (ident, filter, notes) = (event.ident, event.filter, event.fflags);
        if filter == libc::EVFILT_READ {
            return lifeline::heard(event.flags & libc::EV_EOF != 0);
        }
        let pid = ident as pid_t;
        if notes & libc::NOTE_FORK != 0 {
            self.adopt_children(pid);
        }
        if notes & libc::NOTE_EXEC != 0 {
            self.origins.read_shell(pid);
        }
        if notes & libc::NOTE_EXIT != 0 {
            self.alive.remove(&pid);
            self.look_for_orphans();
            if pid == self.leader {
                return Happened::LeaderEnded;
            }
        }
        Happened::FamilyChanged
    }

    pub fn wait_for_exits(&mut self, wait: Duration) {
        let until = Instant::now() + wait;
        while !self.alive.is_empty() {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            self.next(Some(left));
        }
    }

    pub fn signal(&mut self, signal: c_int) {
        self.adopt_orphans();
        let alive: Vec<pid_t> = self.alive().collect();
        self.signal_each(&alive, signal);
    }
}
