#[cfg(target_os = "macos")]
mod mac {
    use std::io::{IsTerminal, Read};
    use std::process::{Command, Stdio};
    use std::sync::mpsc;
    use std::time::Duration;

    const MARKER: &str = "__NOBS_LOGIN_ENV__";
    const TIMEOUT: Duration = Duration::from_secs(5);
    const SKIPPED: [&str; 4] = ["PWD", "OLDPWD", "SHLVL", "_"];

    pub fn adopt() {
        if std::io::stdin().is_terminal() {
            return;
        }
        let Some(vars) = read() else { return };
        for (key, value) in vars {
            if SKIPPED.contains(&key.as_str()) {
                continue;
            }
            // SAFETY: `adopt` runs first in `main`, before the app starts any thread, and the
            // reader thread in `read` has finished, so nothing reads the environment concurrently.
            unsafe { std::env::set_var(key, value) };
        }
    }

    fn read() -> Option<Vec<(String, String)>> {
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into());
        let mut child = Command::new(&shell)
            .args(["-l", "-i", "-c"])
            .arg(format!("printf %s {MARKER}; /usr/bin/env -0"))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut stdout = child.stdout.take()?;
        let (tx, rx) = mpsc::channel();
        let reader = std::thread::spawn(move || {
            let mut out = Vec::new();
            let _ = stdout.read_to_end(&mut out);
            let _ = tx.send(out);
        });
        let Ok(out) = rx.recv_timeout(TIMEOUT) else {
            let _ = child.kill();
            let _ = child.wait();
            let _ = reader.join();
            return None;
        };
        let _ = reader.join();
        let status = child.wait().ok()?;
        status
            .success()
            .then(|| parse(&String::from_utf8_lossy(&out)))?
    }

    fn parse(out: &str) -> Option<Vec<(String, String)>> {
        let (_, env) = out.rsplit_once(MARKER)?;
        let vars: Vec<(String, String)> = env
            .split('\0')
            .filter_map(|entry| entry.split_once('='))
            .filter(|(key, _)| !key.is_empty())
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        vars.iter().any(|(key, _)| key == "PATH").then_some(vars)
    }
}

pub fn adopt() {
    #[cfg(target_os = "macos")]
    mac::adopt();
}
