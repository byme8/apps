use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use super::Shown;

#[derive(Clone, Copy)]
pub struct Clock(pub Instant);

impl Clock {
    pub fn print(&self, who: &str, text: &str) {
        let shown = text.split("&secret=").next().unwrap_or_default();
        let hidden = if shown.len() < text.len() {
            "&secret=..."
        } else {
            ""
        };
        let seconds = self.0.elapsed().as_secs_f32();
        println!("{seconds:7.2}  {who:<8} {shown}{hidden}");
    }
}

pub struct Process {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
}

impl Process {
    pub fn start(clock: Clock, who: &str, words: &[&str], folder: &Path) -> Shown<Self> {
        let mut command = Command::new(std::env::current_exe()?);
        let (role, rest) = words.split_first().ok_or("no role")?;
        command.arg(role).arg(folder).args(rest);
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        clock.print(who, &format!("-- process {} starts", child.id()));
        let stdin = child.stdin.take().ok_or("no stdin")?;
        let stdout = child.stdout.take().ok_or("no stdout")?;
        let (said, lines) = channel();
        let who = who.to_string();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                clock.print(&who, &line);
                let _ = said.send(line);
            }
        });
        Ok(Self {
            child,
            stdin,
            lines,
        })
    }

    pub fn say(&mut self, line: &str) -> Shown {
        writeln!(self.stdin, "{line}")?;
        Ok(())
    }

    pub fn wait(&self, start: &str, seconds: u64) -> Shown<String> {
        let until = Instant::now() + Duration::from_secs(seconds);
        loop {
            let left = until.saturating_duration_since(Instant::now());
            let line = self.lines.recv_timeout(left);
            let line = line.map_err(|_| format!("NOT SEEN in {seconds} s: {start}"))?;
            if line.starts_with(start) {
                return Ok(line);
            }
        }
    }

    pub fn end(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    pub fn forget(&self) {
        self.lines.try_iter().for_each(drop);
    }

    pub fn has_said(&self, start: &str) -> bool {
        self.lines.try_iter().any(|line| line.starts_with(start))
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.end();
    }
}
