#![cfg(target_os = "macos")]

#[path = "../src/process.rs"]
mod process;
#[path = "guard/shell.rs"]
mod shell;

use std::io::{BufRead, BufReader, Read};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use libc::{c_int, kevent, pid_t};

const APP: &str = env!("CARGO_BIN_EXE_aharness-web");
const READY: &[u8] = b"ready\n";
const LIMIT: Duration = Duration::from_secs(15);
const SERVER: &str = "set -m; sleep 600 & echo $!; wait";

struct Started(Vec<pid_t>);

impl Drop for Started {
    fn drop(&mut self) {
        for &pid in &self.0 {
            // SAFETY: kill takes plain integers; the pid is one this test started, and an exited one only fails.
            unsafe { libc::kill(pid, libc::SIGKILL) };
        }
    }
}

struct StandIn {
    server: Child,
    child: pid_t,
}

fn start_stand_in(started: &mut Started) -> StandIn {
    let mut server = process::program(Path::new("/bin/sh"))
        .args(["-c", SERVER])
        .stdout(Stdio::piped())
        .spawn()
        .expect("the stand-in server");
    started.0.push(server.id() as pid_t);
    let mut line = String::new();
    let mut said = BufReader::new(server.stdout.take().expect("its output"));
    said.read_line(&mut line).expect("the child's id");
    let child: pid_t = line.trim().parse().expect("a process id");
    started.0.push(child);
    StandIn { server, child }
}

fn start_unrelated(started: &mut Started) -> Child {
    let child = process::program(Path::new("/bin/sleep"))
        .arg("601")
        .spawn()
        .expect("an unrelated process");
    started.0.push(child.id() as pid_t);
    child
}

fn start_guard(server: &Child, started: &mut Started) -> Child {
    start_guard_as("--guard", server, started)
}

fn start_guard_as(flag: &str, leader: &Child, started: &mut Started) -> Child {
    let mut guard = process::program(Path::new(APP))
        .args([flag, &leader.id().to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .process_group(0)
        .spawn()
        .expect("the guard");
    started.0.push(guard.id() as pid_t);
    let mut said = vec![0u8; READY.len()];
    let output = guard.stdout.as_mut().expect("its output");
    output.read_exact(&mut said).expect("the guard says ready");
    assert_eq!(said, READY);
    guard
}

fn group_of(pid: pid_t) -> pid_t {
    // SAFETY: getpgid takes a plain integer and returns -1 for a process that has ended.
    unsafe { libc::getpgid(pid) }
}

fn is_alive(pid: pid_t) -> bool {
    // SAFETY: signal 0 only checks that the process exists.
    unsafe { libc::kill(pid, 0) == 0 }
}

fn reaped(mut child: Child) -> mpsc::Receiver<ExitStatus> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        if let Ok(status) = child.wait() {
            let _ = sender.send(status);
        }
    });
    receiver
}

fn stop(mut child: Child) {
    child
        .kill()
        .expect("the process this test started is stopped");
    child.wait().expect("and collected");
}

fn ends(child: Child) -> bool {
    reaped(child).recv_timeout(LIMIT).is_ok()
}

fn is_gone_within(pid: pid_t, limit: Duration) -> bool {
    // SAFETY: kqueue takes no arguments and returns a descriptor or -1.
    let queue = unsafe { libc::kqueue() };
    assert!(queue >= 0);
    let watch = kevent {
        ident: pid as usize,
        filter: libc::EVFILT_PROC,
        flags: libc::EV_ADD | libc::EV_ONESHOT,
        fflags: libc::NOTE_EXIT,
        data: 0,
        udata: std::ptr::null_mut(),
    };
    let mut heard = watch;
    let wait = libc::timespec {
        tv_sec: limit.as_secs() as libc::time_t,
        tv_nsec: limit.subsec_nanos().into(),
    };
    // SAFETY: both event pointers outlive the call and the counts of 1 match them; `wait` outlives it.
    let count = unsafe {
        libc::kevent(
            queue,
            &raw const watch,
            1,
            &raw mut heard,
            1,
            &raw const wait,
        )
    };
    // SAFETY: the descriptor was created above and is closed once.
    unsafe { libc::close(queue as c_int) };
    let already_gone = heard.flags & libc::EV_ERROR != 0 && heard.data == libc::ESRCH as isize;
    count > 0 && (already_gone || heard.fflags & libc::NOTE_EXIT != 0)
}

#[test]
fn the_app_dying_ends_the_server_its_child_in_another_group_and_the_guard() {
    // TEST_POINT: R18, kill -9 of the app closes the guard's stdin and no server or command is left
    let mut started = Started(Vec::new());
    let unrelated = start_unrelated(&mut started);
    let stand = start_stand_in(&mut started);
    assert_eq!(group_of(stand.child), stand.child);
    assert_ne!(group_of(stand.child), group_of(stand.server.id() as pid_t));
    let mut guard = start_guard(&stand.server, &mut started);

    drop(guard.stdin.take());

    assert!(ends(guard));
    assert!(ends(stand.server));
    assert!(is_gone_within(stand.child, LIMIT));
    assert!(is_alive(unrelated.id() as pid_t));
    stop(unrelated);
}

#[test]
fn the_server_dying_first_ends_the_child_and_then_the_guard() {
    // TEST_POINT: R18, a server that is killed leaves no command behind, and the guard goes home
    let mut started = Started(Vec::new());
    let unrelated = start_unrelated(&mut started);
    let mut stand = start_stand_in(&mut started);
    let guard = start_guard(&stand.server, &mut started);

    stand.server.kill().expect("the stand-in is killed");

    assert!(ends(stand.server));
    assert!(is_gone_within(stand.child, LIMIT));
    assert!(ends(guard));
    assert!(is_alive(unrelated.id() as pid_t));
    stop(unrelated);
}
