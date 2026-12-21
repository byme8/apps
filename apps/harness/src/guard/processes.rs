use libc::{c_int, c_void, pid_t};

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

pub fn all() -> Vec<Process> {
    let pids = listed(MAX_PROCESSES, |pids, size| {
        // SAFETY: the buffer is `size` bytes long and the call writes whole pids into it.
        unsafe { libc::proc_listallpids(pids, size) }
    });
    pids.into_iter()
        .map(|pid| Process {
            pid,
            // SAFETY: getpgid takes a plain integer and returns -1 for a process that has ended.
            group: unsafe { libc::getpgid(pid) },
            // SAFETY: getsid takes a plain integer and returns -1 for a process that has ended.
            session: unsafe { libc::getsid(pid) },
        })
        .collect()
}
