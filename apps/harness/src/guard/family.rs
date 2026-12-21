use std::collections::HashSet;
use std::io::Write;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::time::{Duration, Instant};

use libc::{c_int, kevent, pid_t, timespec};

use super::processes::{self, Process};

pub const READY: &[u8] = b"ready\n";
const LIFELINE: usize = libc::STDIN_FILENO as usize;
const OWN_EXIT_WAIT: Duration = Duration::from_secs(1);
const TERMINATE_WAIT: Duration = Duration::from_secs(1);
const KILL_WAIT: Duration = Duration::from_millis(200);
const KILL_ROUNDS: usize = 3;

pub fn outlive(server: pid_t) {
    let Some(mut family) = Family::of(server) else {
        return;
    };
    if std::io::stdout().write_all(READY).is_err() {
        return;
    }
    while !matches!(
        family.next(None),
        Happened::AppEnded | Happened::ServerEnded
    ) {}
    family.wait_for_exits(OWN_EXIT_WAIT);
    family.signal(libc::SIGTERM);
    family.wait_for_exits(TERMINATE_WAIT);
    for _ in 0..KILL_ROUNDS {
        family.signal(libc::SIGKILL);
        family.wait_for_exits(KILL_WAIT);
    }
}

enum Happened {
    AppEnded,
    ServerEnded,
    FamilyChanged,
    Nothing,
}

struct Family {
    queue: OwnedFd,
    server: pid_t,
    alive: HashSet<pid_t>,
    leaders: HashSet<pid_t>,
}

impl Family {
    fn of(server: pid_t) -> Option<Self> {
        // SAFETY: kqueue takes no arguments and returns a new descriptor or -1.
        let queue = unsafe { libc::kqueue() };
        if queue < 0 {
            return None;
        }
        // SAFETY: the descriptor was just created and nothing else owns it.
        let queue = unsafe { OwnedFd::from_raw_fd(queue) };
        let mut family = Self {
            queue,
            server,
            alive: HashSet::from([server]),
            leaders: HashSet::from([server]),
        };
        let watched = family.watch(LIFELINE, libc::EVFILT_READ, 0) && family.watch_process(server);
        family.adopt_children(server);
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
        let notes = libc::NOTE_FORK | libc::NOTE_EXIT;
        self.watch(pid as usize, libc::EVFILT_PROC, notes)
    }

    fn adopt(&mut self, pid: pid_t) {
        if pid == std::process::id() as pid_t || self.alive.contains(&pid) {
            return;
        }
        self.leaders.insert(pid);
        if self.watch_process(pid) {
            self.alive.insert(pid);
            self.adopt_children(pid);
        }
    }

    fn adopt_children(&mut self, parent: pid_t) {
        for child in processes::children(parent) {
            self.adopt(child);
        }
    }

    fn adopt_orphans(&mut self) {
        loop {
            let known = self.alive.len();
            for Process {
                pid,
                group,
                session,
            } in processes::all()
            {
                if self.leaders.contains(&group) || self.leaders.contains(&session) {
                    self.adopt(pid);
                }
            }
            if self.alive.len() == known {
                break;
            }
        }
        self.forget_unused_leaders();
    }

    fn forget_unused_leaders(&mut self) {
        let used: HashSet<pid_t> = processes::all()
            .iter()
            .flat_map(|process| [process.group, process.session])
            .collect();
        let alive = &self.alive;
        self.leaders
            .retain(|id| alive.contains(id) || used.contains(id));
    }

    fn next(&mut self, wait: Option<Duration>) -> Happened {
        let limit = wait.map(|wait| timespec {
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
            return Happened::AppEnded;
        }
        let pid = ident as pid_t;
        if notes & libc::NOTE_FORK != 0 {
            self.adopt_children(pid);
            self.forget_unused_leaders();
        }
        if notes & libc::NOTE_EXIT != 0 {
            self.alive.remove(&pid);
            self.adopt_orphans();
            if pid == self.server {
                return Happened::ServerEnded;
            }
        }
        Happened::FamilyChanged
    }

    fn wait_for_exits(&mut self, wait: Duration) {
        let until = Instant::now() + wait;
        while !self.alive.is_empty() {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            self.next(Some(left));
        }
    }

    fn signal(&mut self, signal: c_int) {
        self.adopt_orphans();
        for &pid in &self.alive {
            // SAFETY: kill takes plain integers; the pid was alive at the last event, and an exited one only fails.
            unsafe { libc::kill(pid, signal) };
        }
    }
}
