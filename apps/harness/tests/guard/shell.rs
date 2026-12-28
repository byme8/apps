use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::process::Child;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use libc::pid_t;
use rustix_openpty::openpty;

use super::{LIMIT, Started, ends, is_alive, is_gone_within, process, start_guard_as};

const SOON: Duration = Duration::from_secs(5);
const DAEMON: &str = "perl -MPOSIX -e 'exit if fork; setsid; exit if fork; print \"id daemon=$$ \\n\"; close STDOUT; sleep 604'";

struct Typed {
    shell: Child,
    guard: Child,
    pty: File,
    said: Receiver<String>,
    seen: String,
}

fn start(started: &mut Started) -> Typed {
    let pty = openpty(None, None).expect("a terminal");
    let shell = process::in_terminal(Path::new("/bin/zsh"), pty.user)
        .expect("a command")
        .args(["-f", "-i"])
        .current_dir("/private/tmp")
        .env("PS1", "> ")
        .spawn()
        .expect("a shell");
    started.0.push(shell.id() as pid_t);
    let guard = start_guard_as("--guard-shell", &shell, started);
    let pty = File::from(pty.controller);
    let mut output = pty.try_clone().expect("its output");
    let (tells, said) = mpsc::channel();
    std::thread::spawn(move || {
        let mut piece = [0; 4096];
        while let Ok(count @ 1..) = output.read(&mut piece) {
            let _ = tells.send(String::from_utf8_lossy(&piece[..count]).into_owned());
        }
    });
    let seen = String::new();
    Typed {
        shell,
        guard,
        pty,
        said,
        seen,
    }
}

impl Typed {
    fn types(&mut self, line: &str) {
        writeln!(self.pty, "{line}").expect("the shell takes a line");
    }

    fn starts(&mut self, name: &str, line: &str, started: &mut Started) -> pid_t {
        self.types(line);
        let end = Instant::now() + LIMIT;
        let start = format!("id {name}=");
        loop {
            let pid = self.seen.rsplit(&start).next().and_then(|rest| {
                let (pid, _) = rest.split_once(char::is_whitespace)?;
                pid.parse().ok()
            });
            if let Some(pid) = pid {
                started.0.push(pid);
                return pid;
            }
            let left = end.saturating_duration_since(Instant::now());
            let more = self.said.recv_timeout(left);
            self.seen += &more.unwrap_or_else(|_| panic!("no {name} in {:?}", self.seen));
        }
    }

    fn starts_all(&mut self, started: &mut Started) -> Vec<pid_t> {
        let jobs = [
            ("behind", "sleep 600 & echo id behind=$!"),
            ("nohup", "nohup sleep 601 >/dev/null & echo id nohup=$!"),
            ("disowned", "sleep 602 & disown; echo id disowned=$!"),
            ("daemon", DAEMON),
            (
                "front",
                "sh -c 'echo \"id front=$$ \"; trap \"\" HUP TERM; sleep 603; sleep 603'",
            ),
        ];
        jobs.map(|(name, line)| self.starts(name, line, started))
            .to_vec()
    }
}

#[test]
fn the_app_dying_ends_all_that_began_in_the_shell() {
    // TEST_POINT: D25, after kill -9 of the app nothing of a terminal is left, also not `&`, `nohup` and `disown`
    let mut started = Started(Vec::new());
    let mut typed = start(&mut started);
    let jobs = typed.starts_all(&mut started);
    assert!(jobs.iter().all(|job| is_alive(*job)));

    drop(typed.guard.stdin.take());

    for job in jobs {
        assert!(is_gone_within(job, SOON), "{job}");
    }
    assert!(ends(typed.shell));
    assert!(ends(typed.guard));
}

#[test]
fn a_job_put_away_outlives_its_shell_and_not_the_app() {
    // TEST_POINT: D25, `exit` leaves a disowned job alone, and the end of the app ends it
    let mut started = Started(Vec::new());
    let mut typed = start(&mut started);
    let line = "sleep 605 & disown; echo id disowned=$!";
    let job = typed.starts("disowned", line, &mut started);
    typed.types("exit");
    typed.shell.wait().expect("the shell ends");

    assert!(!is_gone_within(job, Duration::from_secs(2)));
    assert!(matches!(typed.guard.try_wait(), Ok(None)));
    drop(typed.guard.stdin.take());
    assert!(is_gone_within(job, SOON));
    assert!(ends(typed.guard));
}

#[test]
fn a_shell_that_leaves_nothing_takes_its_guard_along() {
    // TEST_POINT: D25, a guard with nothing left to watch goes home while the app lives
    let mut started = Started(Vec::new());
    let mut typed = start(&mut started);
    let _lifeline = typed.guard.stdin.take();
    typed.types("exit");
    typed.shell.wait().expect("the shell ends");
    assert!(ends(typed.guard));
}
