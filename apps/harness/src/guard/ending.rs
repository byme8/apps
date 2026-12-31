use std::io::Write;
use std::time::Duration;

use libc::pid_t;

use super::family::{Family, Happened};
use super::survivors::Survivors;

pub const READY: &[u8] = b"ready\n";
const OWN_EXIT_WAIT: Duration = Duration::from_secs(1);
const TERMINATE_WAIT: Duration = Duration::from_secs(1);
const KILL_WAIT: Duration = Duration::from_millis(200);
const KILL_ROUNDS: usize = 3;
const BETWEEN_LOOKS_IN_SHELL: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leads {
    Server,
    Shell,
}

pub fn outlive(leader: pid_t, leads: Leads) {
    let between_looks = match leads {
        Leads::Server => Duration::ZERO,
        Leads::Shell => BETWEEN_LOOKS_IN_SHELL,
    };
    let Some(mut family) = Family::of(leader, between_looks) else {
        return;
    };
    if std::io::stdout().write_all(READY).is_err() {
        return;
    }
    // SAFETY: the call takes plain values and changes only how soon this thread is run.
    unsafe {
        libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0)
    };
    let mut survivors = Survivors::default();
    loop {
        match family.next(survivors.wait()) {
            Happened::AppEnded => break,
            Happened::Asked(lines) => {
                survivors.asked(&lines, &family);
                survivors.shells_ended(&lines, &family);
            }
            Happened::LeaderEnded if leads == Leads::Server => break,
            _ if family.is_over() => return,
            Happened::FamilyChanged if leads == Leads::Server => survivors.changed(),
            _ => {}
        }
        survivors.go_on(&family);
    }
    family.wait_for_exits(OWN_EXIT_WAIT);
    family.signal(libc::SIGTERM);
    family.wait_for_exits(TERMINATE_WAIT);
    for _ in 0..KILL_ROUNDS {
        family.signal(libc::SIGKILL);
        family.wait_for_exits(KILL_WAIT);
    }
}
