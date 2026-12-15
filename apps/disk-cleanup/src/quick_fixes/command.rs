use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const COMMAND_TIMEOUT: Duration = Duration::from_secs(30);
const CLEANUP_TIMEOUT: Duration = Duration::from_secs(300);

fn output(mut command: Command, timeout: Duration) -> io::Result<String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let read = |mut pipe: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            pipe.read_to_end(&mut bytes)?;
            Ok::<_, io::Error>(String::from_utf8_lossy(&bytes).trim().to_owned())
        })
    };
    let stdout = read(Box::new(child.stdout.take().unwrap()));
    let stderr = read(Box::new(child.stderr.take().unwrap()));
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            let out = stdout
                .join()
                .map_err(|_| io::Error::other("Could not read tool output."))??;
            let error = stderr
                .join()
                .map_err(|_| io::Error::other("Could not read tool errors."))??;
            return if status.success() {
                Ok(out)
            } else {
                let message = error.lines().find(|line| !line.trim().is_empty());
                Err(io::Error::other(
                    message
                        .map(str::to_owned)
                        .unwrap_or_else(|| status.to_string()),
                ))
            };
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "The tool timed out.",
            ));
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

pub(super) fn pnpm(home: &Path, args: &[&str]) -> io::Result<String> {
    let mut command = if cfg!(windows) {
        // pnpm is commonly installed as a cmd shim. The arguments are fixed by the app.
        let mut command = Command::new("cmd.exe");
        command.args(["/d", "/c", "pnpm"]);
        command
    } else {
        Command::new("pnpm")
    };
    command.current_dir(home).args(args);
    let timeout = if args.contains(&"prune") {
        CLEANUP_TIMEOUT
    } else {
        COMMAND_TIMEOUT
    };
    output(command, timeout)
}

pub(super) fn pnpm_store(home: &Path) -> io::Result<PathBuf> {
    let result = pnpm(home, &["store", "path"])?;
    let path = PathBuf::from(result);
    if !path.is_absolute() {
        return Err(io::Error::other(
            "pnpm did not report an absolute store path.",
        ));
    }
    Ok(path)
}

pub(super) fn docker_host(home: Option<&Path>) -> Option<String> {
    if cfg!(windows) {
        return Some("npipe:////./pipe/docker_engine".into());
    }
    let desktop = home.map(|home| home.join(".docker/run/docker.sock"));
    let socket = desktop
        .filter(|path| path.exists())
        .unwrap_or_else(|| PathBuf::from("/var/run/docker.sock"));
    Some(format!("unix://{}", socket.to_str()?))
}

pub(super) fn docker(host: &str, args: &[&str]) -> io::Result<String> {
    let mut command = Command::new("docker");
    command
        .env_remove("DOCKER_CONTEXT")
        .env_remove("DOCKER_HOST")
        .arg("--host")
        .arg(host)
        .args(args);
    let timeout = if args.contains(&"prune") {
        CLEANUP_TIMEOUT
    } else {
        COMMAND_TIMEOUT
    };
    output(command, timeout)
}

#[cfg(target_os = "macos")]
pub(super) fn ios_runtimes() -> io::Result<usize> {
    let mut command = Command::new("/usr/bin/xcrun");
    command.args(["simctl", "list", "runtimes"]);
    let runtimes = output(command, COMMAND_TIMEOUT)?;
    Ok(runtimes
        .lines()
        .filter(|line| line.starts_with("iOS ") && !line.contains("(unavailable"))
        .count())
}

#[cfg(target_os = "macos")]
pub(super) fn open_xcode() -> io::Result<String> {
    let mut command = Command::new("/usr/bin/open");
    command.args(["-a", "Xcode"]);
    output(command, COMMAND_TIMEOUT)
}
