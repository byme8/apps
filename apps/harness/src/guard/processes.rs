use std::collections::HashSet;

use libc::{c_int, c_void, pid_t};

const LAUNCHD: pid_t = 1;
const MAX_CHILDREN: usize = 4096;
const MAX_PROCESSES: usize = 65536;

pub struct Process {
    pub pid: pid_t,
    pub group: pid_t,
    pub session: pid_t,
}

fn listed(most: usize, list: impl FnOnce(*mut c_void, c_int) -> c_int) -> Vec<pid_t> {
    let mut pids: Vec<pid_t> = vec![0; most];
    let size = std::mem::size_of_val(pids.as_slice()) as c_int;
    if list(pids.as_mut_ptr().cast(), size) <= 0 {
        return Vec::new();
    }
    pids.retain(|&pid| pid > 0);
    pids
}

pub fn children(parent: pid_t) -> Vec<pid_t> {
    listed(MAX_CHILDREN, |pids, size| {
        // SAFETY: the buffer is `size` bytes long and the call writes whole pids into it.
        unsafe { libc::proc_listchildpids(parent, pids, size) }
    })
}

pub fn tree(root: pid_t) -> Vec<pid_t> {
    let mut tree = vec![root];
    let mut at = 0;
    while let Some(&parent) = tree.get(at) {
        let children = children(parent).into_iter();
        let new: Vec<pid_t> = children.filter(|child| !tree.contains(child)).collect();
        tree.extend(new);
        at += 1;
    }
    tree
}

impl Process {
    fn of(pid: pid_t) -> Self {
        Self {
            pid,
            // SAFETY: getpgid takes a plain integer and returns -1 for a process that has ended.
            group: unsafe { libc::getpgid(pid) },
            // SAFETY: getsid takes a plain integer and returns -1 for a process that has ended.
            session: unsafe { libc::getsid(pid) },
        }
    }
}

pub fn all() -> Vec<Process> {
    let pids = listed(MAX_PROCESSES, |pids, size| {
        // SAFETY: the buffer is `size` bytes long and the call writes whole pids into it.
        unsafe { libc::proc_listallpids(pids, size) }
    });
    pids.into_iter().map(Process::of).collect()
}

#[derive(Default)]
pub struct Orphans(HashSet<pid_t>);

impl Orphans {
    pub fn new_ones(&mut self) -> Vec<Process> {
        let now: HashSet<pid_t> = children(LAUNCHD).into_iter().collect();
        let new = now.difference(&self.0).copied().map(Process::of).collect();
        self.0 = now;
        new
    }
}
