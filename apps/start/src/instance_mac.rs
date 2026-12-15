use std::io::Write;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;

pub enum Claim {
    First(flume::Receiver<()>),
    Second,
}

fn socket_path() -> PathBuf {
    let capture = if crate::launcher_boot::isolated() {
        "-capture"
    } else {
        ""
    };
    // SAFETY: getuid has no preconditions.
    let uid = unsafe { libc::getuid() };
    std::env::temp_dir().join(format!("nobs-start{capture}-{uid}.sock"))
}

pub fn claim() -> Claim {
    let path = socket_path();
    if let Ok(mut stream) = UnixStream::connect(&path) {
        let _ = stream.write_all(&[1]);
        return Claim::Second;
    }
    let _ = std::fs::remove_file(&path);
    let Ok(listener) = UnixListener::bind(&path) else {
        return Claim::First(flume::unbounded().1);
    };
    let (tx, rx) = flume::unbounded();
    let spawned = std::thread::Builder::new()
        .name("instance".into())
        .spawn(move || {
            for stream in listener.incoming() {
                if stream.is_ok() && tx.send(()).is_err() {
                    break;
                }
            }
        });
    match spawned {
        Ok(_) => Claim::First(rx),
        Err(_) => Claim::First(flume::unbounded().1),
    }
}
