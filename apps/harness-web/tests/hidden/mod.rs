#![allow(dead_code)]

#[path = "../../src/process.rs"]
mod process;

use std::cell::RefCell;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString, ns_string};

const APP: &str = env!("CARGO_BIN_EXE_aharness-web");
const LIMIT: Duration = Duration::from_secs(20);
const LOST: Duration = Duration::from_secs(2);
const LOOK_AGAIN: Duration = Duration::from_millis(50);
const ANSWER: &str = "eval";
const ON_SCREEN: u32 = 1;
const FIELD: &str = "document.querySelector('[aria-label=Message]')";

type Listed = NSArray<NSDictionary<NSString>>;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGWindowListCopyWindowInfo(options: u32, relative: u32) -> *mut Listed;
}

pub struct App {
    child: Child,
    input: Option<ChildStdin>,
    said: Receiver<String>,
    passed: RefCell<Vec<String>>,
    scratch: PathBuf,
}

impl App {
    pub fn start() -> Self {
        Self::start_with(&["--no-console"])
    }

    pub fn start_with(more: &[&str]) -> Self {
        static STARTED: AtomicU32 = AtomicU32::new(0);
        let number = STARTED.fetch_add(1, Ordering::Relaxed);
        let name = format!("harness-hidden-{}-{number}", std::process::id());
        let scratch = std::env::temp_dir().join(name);
        let project = scratch.join("project");
        fs::create_dir_all(&project).expect("a project folder");
        let home = scratch.join("home");
        fs::create_dir(&home).expect("a home of its own");
        fs::write(home.join(".zshrc"), "PS1='%% '\n").expect("a plain shell");
        let mut child = process::program(Path::new(APP))
            .args(["--fake", "--hidden"])
            .args(more)
            .arg("--folder")
            .arg(&project)
            .env("SHELL", "/bin/zsh")
            .env("ZDOTDIR", &home)
            .env("HOME", home)
            .env_remove("A_APPEARANCE")
            .env("HARNESS_DATA_DIR", scratch.join("data"))
            .env("HARNESS_FAKE_SPEED", "fast")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the app");
        let output = BufReader::new(child.stdout.take().expect("its output"));
        let (tell, said) = mpsc::channel();
        std::thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                let _ = tell.send(line);
            }
        });
        let input = child.stdin.take();
        let mut app = Self {
            child,
            input,
            said,
            passed: RefCell::default(),
            scratch,
        };
        app.until(&format!("!!{FIELD} && !{FIELD}.disabled"));
        assert!(!app.is_on_screen());
        app
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    pub fn project(&self) -> PathBuf {
        self.scratch.join("project")
    }

    pub fn page_file(&self) -> PathBuf {
        self.project().join("no-such-page.html")
    }

    pub fn appearance_file(&self) -> PathBuf {
        self.scratch.join("home/.apps/appearance.txt")
    }

    pub fn order(&mut self, order: &str) {
        let input = self.input.as_mut().expect("the app still listens");
        writeln!(input, "{order}").expect("the order is taken");
    }

    pub fn hear(&self, start: &str, limit: Duration) -> Option<String> {
        let end = Instant::now() + limit;
        let mut passed = self.passed.borrow_mut();
        if let Some(at) = passed.iter().position(|line| line.starts_with(start)) {
            return Some(passed.remove(at)[start.len()..].trim().to_string());
        }
        loop {
            let left = end.saturating_duration_since(Instant::now());
            let line = self.said.recv_timeout(left).ok()?;
            if let Some(rest) = line.strip_prefix(start) {
                return Some(rest.trim().to_string());
            }
            if !line.starts_with(ANSWER) {
                passed.push(line);
            }
        }
    }

    fn answer(&mut self, script: &str, limit: Duration) -> Option<String> {
        let (script, mark) = marked(script);
        let end = Instant::now() + limit;
        self.order(&format!("eval {script}"));
        loop {
            let left = end.saturating_duration_since(Instant::now());
            let answer = self.hear(ANSWER, left)?;
            if let Some(answer) = answer.trim_matches('"').strip_prefix(&mark) {
                return Some(answer.to_string());
            }
        }
    }

    pub fn eval(&mut self, script: &str) -> String {
        let answer = self.answer(script, LIMIT);
        answer.unwrap_or_else(|| panic!("no answer of the page to {script}"))
    }

    pub fn until(&mut self, script: &str) {
        let end = Instant::now() + LIMIT;
        while self.answer(script, LOST).as_deref() != Some("true") {
            assert!(Instant::now() < end, "never came true: {script}");
            std::thread::sleep(LOOK_AGAIN);
        }
    }

    pub fn show_page(&mut self, html: &str) {
        fs::write(self.page_file(), html).expect("the page");
        self.say("page-broken");
        self.until("document.querySelectorAll('iframe').length === 1");
    }

    pub fn say(&mut self, message: &str) {
        self.until(&format!("!!{FIELD} && {FIELD}.value === ''"));
        self.eval(&format!(
            "{FIELD}.focus(), document.execCommand('insertText', false, '{message}')"
        ));
        self.until("document.querySelector('[aria-label=Send]')?.disabled === false");
        self.eval("document.querySelector('[aria-label=Send]').click()");
    }

    pub fn is_on_screen(&self) -> bool {
        // SAFETY: the function follows the Create rule, and its array of dictionaries is an
        // NSArray of NSDictionary with string keys.
        let listed = unsafe { Retained::from_raw(CGWindowListCopyWindowInfo(ON_SCREEN, 0)) };
        listed.is_some_and(|listed| {
            listed.iter().any(|window| {
                let owner = window.objectForKey(ns_string!("kCGWindowOwnerPID"));
                let owner = owner.and_then(|owner| owner.downcast::<NSNumber>().ok());
                owner.is_some_and(|owner| owner.as_u32() == self.pid())
            })
        })
    }

    pub fn ended(&mut self) -> Option<i32> {
        let end = Instant::now() + LIMIT;
        while Instant::now() < end {
            assert!(!self.is_on_screen());
            if let Some(status) = self.child.try_wait().expect("the app is ours") {
                return status.code();
            }
            std::thread::sleep(LOOK_AGAIN);
        }
        panic!("the app did not end");
    }

    pub fn kill(&mut self) {
        self.child.kill().expect("the app is ours");
        self.child.wait().expect("and collected");
    }

    pub fn helpers(&self) -> Vec<u32> {
        let listed = process::program(Path::new("/bin/ps"))
            .args(["-axo", "pid=,ppid="])
            .output()
            .expect("the list of processes");
        let listed = String::from_utf8_lossy(&listed.stdout).into_owned();
        let pairs = listed.lines().filter_map(|line| {
            let mut words = line.split_whitespace().map(str::parse::<u32>);
            Some((words.next()?.ok()?, words.next()?.ok()?))
        });
        let own = pairs.filter(|&(_, parent)| parent == self.pid());
        own.map(|(pid, _)| pid).collect()
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.scratch);
    }
}

pub fn marked(script: &str) -> (String, String) {
    static ASKED: AtomicU32 = AtomicU32::new(0);
    let mark = format!("{}#", ASKED.fetch_add(1, Ordering::Relaxed));
    let script = script.replace('\n', " ");
    (format!("'{mark}' + String(({script}))"), mark)
}

pub fn are_gone(pids: &[u32]) -> bool {
    let end = Instant::now() + LIMIT;
    let is_alive = |&pid: &u32| {
        // SAFETY: signal 0 only checks that the process exists.
        unsafe { libc::kill(pid.cast_signed(), 0) == 0 }
    };
    while pids.iter().any(is_alive) {
        if Instant::now() > end {
            return false;
        }
        std::thread::sleep(LOOK_AGAIN);
    }
    true
}
