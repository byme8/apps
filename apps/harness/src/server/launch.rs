use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::pin::pin;
use std::process::{Child, ChildStderr, ChildStdout, Stdio};
use std::time::Duration;

use async_io::Timer;
use flume::Receiver;
use futures::future::{Either, select};
use serde::Deserialize;

use super::bundle;
use super::event::Failure;
use super::stderr::StderrTail;
use crate::args::ServerArgs;
use crate::guard::Guard;
use crate::guard::told::{EndedShell, Survivor};
use crate::process;

const TOKEN_BYTES: usize = 32;
const START_WAIT: Duration = Duration::from_secs(15);
const EXIT_WAIT: Duration = Duration::from_secs(2);

#[derive(Deserialize)]
struct Listening {
    port: u16,
}

pub struct Server {
    child: Child,
    exited: Receiver<()>,
    stderr: StderrTail,
    guard: Guard,
    pub port: u16,
    pub token: String,
}

impl Server {
    pub async fn start(runtime: &Path, data: &Path, args: ServerArgs) -> Result<Self, Failure> {
        let failed = |message: String| Failure {
            message,
            stderr: String::new(),
        };
        let bundle = bundle::unpack(data).map_err(|e| {
            failed(format!(
                "The agent server could not be written to disk: {e}"
            ))
        })?;
        let token = token().map_err(|e| failed(format!("The system gave no random bytes: {e}")))?;
        let mut command = process::program(runtime);
        command
            .arg(&bundle)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(test)]
        if let Some(home) = std::env::var_os("HARNESS_SERVER_HOME") {
            command.env("HOME", home);
        }
        if let Some(own_folder) = bundle.parent() {
            command.current_dir(own_folder);
        }
        let mut child = command.spawn().map_err(|e| {
            failed(format!(
                "{} could not start the agent server: {e}",
                runtime.display()
            ))
        })?;
        let guard = match Guard::over(child.id()) {
            Ok(guard) => guard,
            Err(reason) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(failed(format!(
                    "The guard that ends every agent when Harness closes did not start: {reason}. The agent server was stopped, so nothing was left running. Press Retry to try again."
                )));
            }
        };
        let stderr = StderrTail::default();
        if let Some(said) = child.stderr.take() {
            keep(said, stderr.clone());
        }
        let (lines, exited) = follow(child.stdout.take());
        if let Some(stdin) = &mut child.stdin {
            let _ = writeln!(stdin, "{token}");
        }
        let mut server = Self {
            child,
            exited,
            stderr,
            guard,
            port: 0,
            token,
        };
        let line = match select(pin!(lines.recv_async()), Timer::after(START_WAIT)).await {
            Either::Left((line, _)) => line.unwrap_or_default(),
            Either::Right(_) => String::new(),
        };
        if let Ok(Listening { port }) = serde_json::from_str(&line) {
            server.port = port;
            return Ok(server);
        }
        let stderr = server.stop().await;
        Err(Failure {
            message: "The agent server did not start.".into(),
            stderr,
        })
    }

    pub fn follow_processes(&mut self, told: impl FnMut(Vec<Survivor>) + Send + 'static) {
        self.guard.follow(told);
    }

    pub fn end_process(&mut self, pid: i32) {
        self.guard.end(pid);
    }

    pub fn end_shells(&mut self, shells: &[EndedShell]) {
        self.guard.end_shells(shells);
    }

    pub async fn stop(mut self) -> String {
        select(pin!(self.exited.recv_async()), Timer::after(EXIT_WAIT)).await;
        let _ = self.child.kill();
        let _ = self.child.wait();
        self.stderr.text()
    }
}

fn token() -> Result<String, getrandom::Error> {
    let mut bytes = [0; TOKEN_BYTES];
    getrandom::fill(&mut bytes)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn keep(mut said: ChildStderr, tail: StderrTail) {
    std::thread::spawn(move || {
        let mut buffer = [0; 4096];
        while let Ok(count @ 1..) = said.read(&mut buffer) {
            tail.push(&buffer[..count]);
        }
    });
}

fn follow(stdout: Option<ChildStdout>) -> (Receiver<String>, Receiver<()>) {
    let (first, line) = flume::bounded(1);
    let (running, exited) = flume::bounded::<()>(1);
    std::thread::spawn(move || {
        let Some(stdout) = stdout else { return };
        let mut stdout = BufReader::new(stdout);
        let mut said = String::new();
        if stdout.read_line(&mut said).is_ok() {
            let _ = first.send(said);
        }
        let _ = std::io::copy(&mut stdout, &mut std::io::sink());
        drop(running);
    });
    (line, exited)
}
